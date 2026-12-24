use super::*;
use crate::repositories::agents::{SqliteAgentRunRepository, SqliteAgentRunRepositoryDeps};
use crate::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use crate::repositories::sessions::{SqliteSessionRepository, SqliteSessionRepositoryDeps};
use cyrano_domain::entities::{AgentRun, Message, MessageId, Project, ProjectId, Session, ToolCallId};
use cyrano_domain::repositories::{AgentRunRepository, ProjectRepository, SessionRepository};
use cyrano_domain::value_objects::{AgentRunEnd, AgentRunState, Role, ToolCallStatus, ToolKind};
use serde_json::json;
use time::{Duration, OffsetDateTime};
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

/// Saves a run of that session, already over, with its prompt.
async fn save_run(database: &Arc<SqliteClient>, session_id: SessionId, number: u128) -> AgentRunId {
    let now = OffsetDateTime::UNIX_EPOCH;
    let prompt = Message {
        id: MessageId(Uuid::from_u128(number)),
        session_id,
        role: Role::User,
        blocks: vec![],
        model: None,
        usage: None,
        provider_state: None,
        created_at: now,
    };
    let run = AgentRun {
        state: AgentRunState::Ended(AgentRunEnd::Replied),
        ..AgentRun::new(AgentRunId(Uuid::from_u128(number)), session_id, prompt.id, now)
    };
    SqliteAgentRunRepository::new(SqliteAgentRunRepositoryDeps {
        database: database.clone(),
    })
    .create(&run, &prompt)
    .await
    .unwrap();
    run.id
}

/// A call that started that many milliseconds in.
fn call(session_id: SessionId, run_id: AgentRunId, started_at: u32) -> ToolCall {
    ToolCall {
        id: ToolCallId(Uuid::from_u128(
            run_id.0.as_u128() * 1000 + u128::from(started_at),
        )),
        session_id,
        run_id,
        tool_use_id: "t1".into(),
        name: "bash".into(),
        kind: ToolKind::Bash,
        input: json!({"command": "ls"}),
        output: None,
        status: ToolCallStatus::AwaitingPermission,
        meta: json!({}),
        started_at: OffsetDateTime::UNIX_EPOCH + Duration::milliseconds(started_at.into()),
        finished_at: None,
    }
}

fn repository(database: &Arc<SqliteClient>) -> SqliteToolCallRepository {
    let database = database.clone();
    SqliteToolCallRepository::new(SqliteToolCallRepositoryDeps { database })
}

#[tokio::test]
async fn saving_again_updates_the_call() {
    let database = database().await;
    let session_id = save_session(&database, 100).await;
    let run_id = save_run(&database, session_id, 1).await;
    let calls = repository(&database);
    let asked = call(session_id, run_id, 0);
    let done = ToolCall {
        status: ToolCallStatus::Done,
        output: Some("a b".into()),
        meta: json!({"lines": 1}),
        finished_at: Some(OffsetDateTime::UNIX_EPOCH + Duration::milliseconds(4)),
        ..asked.clone()
    };

    calls.save(&asked).await.unwrap();
    assert_eq!(calls.list_by_session(session_id).await, Ok(vec![asked]));
    calls.save(&done).await.unwrap();

    assert_eq!(calls.list_by_session(session_id).await, Ok(vec![done]));
}

#[tokio::test]
async fn calls_are_listed_by_session_and_by_run_in_the_order_they_started() {
    let database = database().await;
    let session_id = save_session(&database, 100).await;
    let other = save_session(&database, 101).await;
    let first = save_run(&database, session_id, 1).await;
    let second = save_run(&database, session_id, 2).await;
    let of_other = save_run(&database, other, 3).await;
    let calls = repository(&database);
    for call in [
        call(session_id, second, 3),
        call(session_id, first, 2),
        call(session_id, first, 1),
        call(other, of_other, 1),
    ] {
        calls.save(&call).await.unwrap();
    }

    let of_session = calls.list_by_session(session_id).await;
    let of_run = calls.list_by_run(first).await;

    let of_first = vec![call(session_id, first, 1), call(session_id, first, 2)];
    let all = [of_first.clone(), vec![call(session_id, second, 3)]].concat();
    assert_eq!(of_session, Ok(all));
    assert_eq!(of_run, Ok(of_first));
}
