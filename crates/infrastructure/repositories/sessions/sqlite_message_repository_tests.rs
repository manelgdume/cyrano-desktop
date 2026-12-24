use super::*;
use crate::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use crate::repositories::sessions::{SqliteSessionRepository, SqliteSessionRepositoryDeps};
use cyrano_domain::entities::{Project, ProjectId, Session};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::{ProjectRepository, SessionRepository};
use cyrano_domain::value_objects::{Block, ModelRef, ProviderState, Role, Usage};
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

/// An empty database, but for a project.
async fn database() -> Arc<SqliteClient> {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let project = Project::new(PROJECT, "api", "/code/api", OffsetDateTime::UNIX_EPOCH).unwrap();
    SqliteProjectRepository::new(SqliteProjectRepositoryDeps {
        database: database.clone(),
    })
    .save(&project)
    .await
    .unwrap();
    database
}

/// Saves a session of `PROJECT`.
async fn save_session(database: &Arc<SqliteClient>, number: u128) -> SessionId {
    let session = Session::new(
        SessionId(Uuid::from_u128(number)),
        PROJECT,
        OffsetDateTime::UNIX_EPOCH,
    );
    SqliteSessionRepository::new(SqliteSessionRepositoryDeps {
        database: database.clone(),
    })
    .create(&session)
    .await
    .unwrap();
    session.id
}

fn prompt(session_id: SessionId) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(500)),
        session_id,
        role: Role::User,
        blocks: vec![Block::Text {
            text: "fix the login bug".into(),
        }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// Written at the same time as the prompt: their order comes from insertion.
fn reply(session_id: SessionId) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(400)),
        role: Role::Assistant,
        blocks: vec![
            Block::Thinking {
                text: "hmm".into(),
                duration_ms: Some(1500),
            },
            Block::ToolUse {
                id: "t1".into(),
                name: "grep".into(),
                input: json!({"pattern": "login"}),
            },
        ],
        model: Some(ModelRef::new("anthropic", "claude-opus-5-5")),
        usage: Some(Usage {
            input_tokens: 10,
            output_tokens: 5,
            cache_read_tokens: 2,
            cache_write_tokens: 1,
        }),
        provider_state: Some(ProviderState {
            provider: "anthropic".into(),
            data: "{}".into(),
        }),
        ..prompt(session_id)
    }
}

/// The messages of two sessions, each with a prompt and its reply.
async fn repository() -> (SqliteMessageRepository, SessionId, SessionId) {
    let database = database().await;
    let session_id = save_session(&database, 100).await;
    let other = save_session(&database, 101).await;
    let messages = SqliteMessageRepository::new(SqliteMessageRepositoryDeps { database });
    for message in [prompt(session_id), reply(session_id)] {
        messages.create(&message).await.unwrap();
    }
    messages.create(&of_other(other)).await.unwrap();
    (messages, session_id, other)
}

fn of_other(session_id: SessionId) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(600)),
        ..prompt(session_id)
    }
}

#[tokio::test]
async fn the_messages_of_a_session_come_back_whole_and_in_the_order_they_were_added() {
    let (messages, session_id, other) = repository().await;

    let found = messages.list_by_session(session_id).await;

    assert_eq!(found, Ok(vec![prompt(session_id), reply(session_id)]));
    assert_eq!(messages.list_by_session(other).await, Ok(vec![of_other(other)]));
}

#[tokio::test]
async fn a_session_is_cut_at_a_message_and_the_others_stay() {
    let (messages, session_id, other) = repository().await;

    messages
        .delete_from(session_id, reply(session_id).id)
        .await
        .unwrap();

    let left = messages.list_by_session(session_id).await;
    assert_eq!(left, Ok(vec![prompt(session_id)]));
    assert_eq!(messages.list_by_session(other).await, Ok(vec![of_other(other)]));
}

#[tokio::test]
async fn nothing_is_cut_at_a_message_of_another_session() {
    let (messages, session_id, other) = repository().await;

    messages
        .delete_from(session_id, of_other(other).id)
        .await
        .unwrap();

    assert_eq!(messages.list_by_session(session_id).await.unwrap().len(), 2);
    assert_eq!(messages.list_by_session(other).await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_message_is_added_once() {
    let (messages, session_id, _) = repository().await;

    let error = messages.create(&prompt(session_id)).await.unwrap_err();

    assert!(matches!(error, StorageError::Conflict(_)), "{error}");
}
