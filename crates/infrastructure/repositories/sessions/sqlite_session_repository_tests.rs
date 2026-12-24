use super::*;
use crate::repositories::agents::{SqliteAgentRunRepository, SqliteAgentRunRepositoryDeps};
use crate::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use crate::repositories::sessions::{
    SqliteMessageRepository, SqliteMessageRepositoryDeps, SqliteToolCallRepository,
    SqliteToolCallRepositoryDeps,
};
use cyrano_domain::entities::{
    AgentRun, AgentRunId, Message, MessageId, Project, ProjectId, ToolCall, ToolCallId,
};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::{
    AgentRunRepository, MessageRepository, ProjectRepository, ToolCallRepository,
};
use cyrano_domain::value_objects::{Block, ModelRef, Role, ToolCallStatus, ToolKind};
use serde_json::Value;
use time::Duration;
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

fn sessions(database: &Arc<SqliteClient>) -> SqliteSessionRepository {
    let database = database.clone();
    SqliteSessionRepository::new(SqliteSessionRepositoryDeps { database })
}

fn session(number: u128) -> Session {
    let created_at = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
    Session {
        title: format!("task {number}"),
        branch: Some(format!("agent/task-{number}")),
        model: Some(ModelRef::new("anthropic", "claude-opus-5-5")),
        ..Session::new(SessionId(Uuid::from_u128(number)), PROJECT, created_at)
    }
}

fn archived(number: u128) -> Session {
    Session {
        archived: true,
        ..session(number)
    }
}

/// With everything that can be picked, picked.
fn tuned(number: u128) -> Session {
    Session {
        base_branch: Some("develop".into()),
        worktree_path: Some("/code/api-1".into()),
        agent_mode: AgentMode::Plan,
        effort: Some(Effort::High),
        fast: true,
        compact_at: Some(100_000),
        ..session(number)
    }
}

fn later() -> OffsetDateTime {
    session(1).updated_at + Duration::HOUR
}

#[tokio::test]
async fn a_session_is_stored_whole() {
    let sessions = sessions(&database().await);

    sessions.create(&tuned(1)).await.unwrap();

    assert_eq!(sessions.get(tuned(1).id).await, Ok(Some(tuned(1))));
}

#[tokio::test]
async fn each_thing_that_changes_is_stored_and_the_other_sessions_stay() {
    let sessions = sessions(&database().await);
    sessions.create(&session(1)).await.unwrap();
    sessions.create(&session(2)).await.unwrap();
    let expected = Session {
        title: "renamed".into(),
        branch: Some("agent/renamed".into()),
        model: Some(ModelRef::new("openai", "gpt")),
        archived: true,
        updated_at: later(),
        ..tuned(1)
    };
    let changes = SessionChanges {
        title: Some("renamed".into()),
        branch: Some("agent/renamed".into()),
        base_branch: Change::Set("develop".into()),
        worktree_path: Change::Set("/code/api-1".into()),
        agent_mode: Some(AgentMode::Plan),
        model: Change::Set(ModelRef::new("openai", "gpt")),
        effort: Change::Set(Effort::High),
        fast: Some(true),
        compact_at: Change::Set(100_000),
        archived: Some(true),
    };

    let updated = sessions.update(expected.id, changes, later()).await;

    assert_eq!(updated, Ok(Some(expected.clone())));
    assert_eq!(sessions.get(expected.id).await, Ok(Some(expected)));
    assert_eq!(sessions.get(session(2).id).await, Ok(Some(session(2))));
}

#[tokio::test]
async fn what_is_reset_is_no_longer_stored() {
    let sessions = sessions(&database().await);
    sessions.create(&tuned(1)).await.unwrap();
    let changes = SessionChanges {
        base_branch: Change::Reset,
        worktree_path: Change::Reset,
        model: Change::Reset,
        effort: Change::Reset,
        compact_at: Change::Reset,
        ..SessionChanges::default()
    };

    let updated = sessions.update(tuned(1).id, changes, later()).await;

    let expected = Session {
        base_branch: None,
        worktree_path: None,
        model: None,
        effort: None,
        compact_at: None,
        updated_at: later(),
        ..tuned(1)
    };
    assert_eq!(updated, Ok(Some(expected)));
}

/// The user picks a mode while the agent gets its worktree.
#[tokio::test]
async fn changes_made_at_the_same_time_are_all_kept() {
    let sessions = sessions(&database().await);
    sessions.create(&session(1)).await.unwrap();
    let mode = SessionChanges {
        agent_mode: Some(AgentMode::Plan),
        ..SessionChanges::default()
    };
    let worktree = SessionChanges {
        worktree_path: Change::Set("/code/api-1".into()),
        ..SessionChanges::default()
    };
    let id = session(1).id;

    let (one, other) = tokio::join!(
        sessions.update(id, mode, later()),
        sessions.update(id, worktree, later())
    );

    assert!(one.is_ok() && other.is_ok(), "{one:?} {other:?}");
    let expected = Session {
        agent_mode: AgentMode::Plan,
        worktree_path: Some("/code/api-1".into()),
        updated_at: later(),
        ..session(1)
    };
    assert_eq!(sessions.get(id).await, Ok(Some(expected)));
}

#[tokio::test]
async fn a_change_does_not_bring_a_deleted_session_back() {
    let sessions = sessions(&database().await);
    sessions.create(&session(1)).await.unwrap();
    sessions.delete(session(1).id).await.unwrap();

    let updated = sessions
        .update(session(1).id, SessionChanges::default(), later())
        .await;

    assert_eq!(updated, Ok(None));
    assert_eq!(sessions.get(session(1).id).await, Ok(None));
}

#[tokio::test]
async fn archived_sessions_are_listed_apart() {
    let sessions = sessions(&database().await);
    for session in [session(3), archived(1), session(2)] {
        sessions.create(&session).await.unwrap();
    }

    assert_eq!(sessions.list_active().await, Ok(vec![session(2), session(3)]));
    assert_eq!(sessions.list_archived().await, Ok(vec![archived(1)]));
}

#[tokio::test]
async fn a_deleted_session_takes_its_messages_with_it() {
    let database = database().await;
    let (sessions, messages) = (sessions(&database), messages(&database));
    sessions.create(&session(1)).await.unwrap();
    messages.create(&said(1, 1, "hello")).await.unwrap();

    sessions.delete(session(1).id).await.unwrap();

    assert_eq!(sessions.get(session(1).id).await, Ok(None));
    assert_eq!(messages.list_by_session(session(1).id).await, Ok(vec![]));
}

#[tokio::test]
async fn sessions_require_an_existing_project() {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());

    let StorageError::Unavailable(reason) = sessions(&database).create(&session(1)).await.unwrap_err() else {
        panic!("it is a conflict");
    };

    assert!(reason.contains("FOREIGN KEY constraint failed"), "{reason}");
}

fn messages(database: &Arc<SqliteClient>) -> SqliteMessageRepository {
    let database = database.clone();
    SqliteMessageRepository::new(SqliteMessageRepositoryDeps { database })
}

/// A message of the session `session_number`.
fn said(number: u128, session_number: u128, text: &str) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(number)),
        session_id: session(session_number).id,
        role: Role::User,
        blocks: vec![Block::Text { text: text.into() }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// Sessions 1 to 3, of which 3 is archived, where these messages were said in this order.
async fn conversations(said_in: &[(u128, &str)]) -> SqliteSessionRepository {
    let database = database().await;
    let sessions = sessions(&database);
    for session in [session(1), session(2), archived(3)] {
        sessions.create(&session).await.unwrap();
    }
    for (number, (session_number, text)) in (1..).zip(said_in) {
        let message = said(number, *session_number, text);
        messages(&database).create(&message).await.unwrap();
    }
    sessions
}

/// Case does not matter, and `%`, `_` and `\\` stand for themselves.
#[tokio::test]
async fn sessions_are_found_by_what_was_said_in_them() {
    let sessions = conversations(&[
        (1, "fix the login bug"),
        (2, r"it is 100% in C:\a_b"),
        (1, "Login again"),
    ])
    .await;

    for (text, expected) in [
        ("LOGIN", vec![session(1)]),
        ("i", vec![session(1), session(2)]),
        ("0%", vec![session(2)]),
        ("%fix%", vec![]),
        ("a_b", vec![session(2)]),
        ("f_x", vec![]),
        (r"C:\a", vec![session(2)]),
    ] {
        assert_eq!(sessions.search(text, 10).await, Ok(expected), "{text}");
    }
}

#[tokio::test]
async fn the_last_ones_to_say_it_are_kept_and_archived_ones_do_not_take_their_place() {
    let sessions = conversations(&[(1, "login"), (2, "login"), (1, "login"), (3, "login")]).await;

    assert_eq!(sessions.search("login", 1).await, Ok(vec![session(1)]));
}

/// Session 1 with a run whose call 5 started a subagent, where "login" was said.
async fn with_subagent(database: &Arc<SqliteClient>) -> Session {
    sessions(database).create(&session(1)).await.unwrap();
    let run = AgentRun::new(
        AgentRunId(Uuid::from_u128(9)),
        session(1).id,
        MessageId(Uuid::from_u128(9)),
        OffsetDateTime::UNIX_EPOCH,
    );
    SqliteAgentRunRepository::new(SqliteAgentRunRepositoryDeps {
        database: database.clone(),
    })
    .create(&run, &said(9, 1, "look into it"))
    .await
    .unwrap();
    let call = ToolCall {
        id: ToolCallId(Uuid::from_u128(5)),
        session_id: session(1).id,
        run_id: run.id,
        tool_use_id: "1".into(),
        name: "spawn_agent".into(),
        kind: ToolKind::Agent,
        input: Value::Null,
        output: None,
        status: ToolCallStatus::Running,
        meta: Value::Null,
        started_at: OffsetDateTime::UNIX_EPOCH,
        finished_at: None,
    };
    SqliteToolCallRepository::new(SqliteToolCallRepositoryDeps {
        database: database.clone(),
    })
    .save(&call)
    .await
    .unwrap();
    let subagent = Session {
        parent_id: Some(session(1).id),
        ..tuned(5)
    };
    sessions(database).create(&subagent).await.unwrap();
    messages(database).create(&said(10, 5, "login")).await.unwrap();
    subagent
}

#[tokio::test]
async fn a_subagent_is_only_found_by_its_id() {
    let database = database().await;
    let subagent = with_subagent(&database).await;
    let sessions = sessions(&database);

    assert_eq!(sessions.get(subagent.id).await, Ok(Some(subagent)));
    assert_eq!(sessions.list_active().await, Ok(vec![session(1)]));
    assert_eq!(sessions.list_archived().await, Ok(vec![]));
    assert_eq!(sessions.search("login", 10).await, Ok(vec![]));
}

#[tokio::test]
async fn a_subagent_goes_with_its_parent_and_with_the_prompt_it_was_started_for() {
    for rewound in [false, true] {
        let database = database().await;
        let subagent = with_subagent(&database).await;

        if rewound {
            let prompt = MessageId(Uuid::from_u128(9));
            messages(&database)
                .delete_from(session(1).id, prompt)
                .await
                .unwrap();
        } else {
            sessions(&database).delete(session(1).id).await.unwrap();
        }

        assert_eq!(sessions(&database).get(subagent.id).await, Ok(None), "{rewound}");
    }
}
