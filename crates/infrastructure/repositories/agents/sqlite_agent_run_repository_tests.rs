use super::*;
use crate::repositories::projects::{SqliteProjectRepository, SqliteProjectRepositoryDeps};
use crate::repositories::sessions::{
    SqliteMessageRepository, SqliteMessageRepositoryDeps, SqliteSessionRepository,
    SqliteSessionRepositoryDeps, SqliteToolCallRepository, SqliteToolCallRepositoryDeps,
};
use cyrano_domain::entities::{MessageId, Project, ProjectId, Session, ToolCall, ToolCallId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::{
    MessageRepository, ProjectRepository, SessionRepository, ToolCallRepository,
};
use cyrano_domain::value_objects::{AgentRunEnd, AgentRunState, Block, Role, ToolCallStatus, ToolKind};
use serde_json::Value;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const REPLIED: AgentRunState = AgentRunState::Ended(AgentRunEnd::Replied);

/// With `PROJECT` and its sessions 1 to 3, of which 3 is archived.
async fn database() -> Arc<SqliteClient> {
    let database = Arc::new(SqliteClient::open_in_memory().await.unwrap());
    let project = Project::new(PROJECT, "api", "/code/api", OffsetDateTime::UNIX_EPOCH).unwrap();
    SqliteProjectRepository::new(SqliteProjectRepositoryDeps {
        database: database.clone(),
    })
    .save(&project)
    .await
    .unwrap();
    let sessions = SqliteSessionRepository::new(SqliteSessionRepositoryDeps {
        database: database.clone(),
    });
    for number in 1..=3 {
        let session = Session {
            archived: number == 3,
            ..Session::new(session(number), PROJECT, OffsetDateTime::UNIX_EPOCH)
        };
        sessions.create(&session).await.unwrap();
    }
    database
}

fn repository(database: &Arc<SqliteClient>) -> SqliteAgentRunRepository {
    let database = database.clone();
    SqliteAgentRunRepository::new(SqliteAgentRunRepositoryDeps { database })
}

fn messages(database: &Arc<SqliteClient>) -> SqliteMessageRepository {
    let database = database.clone();
    SqliteMessageRepository::new(SqliteMessageRepositoryDeps { database })
}

fn session(number: u128) -> SessionId {
    SessionId(Uuid::from_u128(number))
}

/// The run `number`, of this session. It answers the prompt with the same number.
fn run(number: u128, session_number: u128, state: AgentRunState) -> AgentRun {
    let id = AgentRunId(Uuid::from_u128(number));
    let prompt_id = MessageId(Uuid::from_u128(number));
    AgentRun {
        state,
        context_tokens: 42,
        ..AgentRun::new(id, session(session_number), prompt_id, OffsetDateTime::UNIX_EPOCH)
    }
}

fn prompt_of(run: &AgentRun) -> Message {
    Message {
        id: run.prompt_id,
        session_id: run.session_id,
        role: Role::User,
        blocks: vec![Block::Text { text: "Hi".into() }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: run.created_at,
    }
}

async fn create_all(runs: &SqliteAgentRunRepository, all: &[AgentRun]) {
    for run in all {
        runs.create(run, &prompt_of(run)).await.unwrap();
    }
}

#[tokio::test]
async fn a_run_is_stored_with_its_prompt() {
    let database = database().await;
    let run = run(1, 1, AgentRunState::Queued);

    repository(&database)
        .create(&run, &prompt_of(&run))
        .await
        .unwrap();

    assert_eq!(repository(&database).get(run.id).await, Ok(Some(run.clone())));
    let kept = messages(&database).list_by_session(session(1)).await;
    assert_eq!(kept, Ok(vec![prompt_of(&run)]));
}

/// Two at once would write in the same worktree. The user's prompt is not sent then.
#[tokio::test]
async fn a_session_has_one_run_going_and_a_second_one_leaves_no_prompt() {
    let database = database().await;
    let runs = repository(&database);
    create_all(&runs, &[run(1, 1, AgentRunState::Running)]).await;
    let second = run(2, 1, AgentRunState::Queued);

    let error = runs.create(&second, &prompt_of(&second)).await.unwrap_err();

    assert!(matches!(error, StorageError::Conflict(_)), "{error}");
    let kept = messages(&database).list_by_session(session(1)).await.unwrap();
    assert_eq!(kept.len(), 1);
}

#[tokio::test]
async fn an_update_keeps_every_state_as_it_is() {
    let runs = repository(&database().await);
    let created = run(1, 1, AgentRunState::Queued);
    create_all(&runs, std::slice::from_ref(&created)).await;
    let reason = Some("unsafe".to_string());
    let message = "no key".to_string();
    for state in [
        AgentRunState::Running,
        AgentRunState::NeedsPermission,
        REPLIED,
        AgentRunState::Ended(AgentRunEnd::ReadyForReview),
        AgentRunState::Ended(AgentRunEnd::PlanPresented),
        AgentRunState::Ended(AgentRunEnd::StepLimit),
        AgentRunState::Ended(AgentRunEnd::OutputLimit),
        AgentRunState::Ended(AgentRunEnd::Declined { reason }),
        AgentRunState::Ended(AgentRunEnd::Declined { reason: None }),
        AgentRunState::Ended(AgentRunEnd::Stopped),
        AgentRunState::Ended(AgentRunEnd::Interrupted),
        AgentRunState::Ended(AgentRunEnd::Failed { message }),
    ] {
        let updated = AgentRun {
            state,
            context_tokens: 500,
            started_at: Some(OffsetDateTime::UNIX_EPOCH + Duration::MINUTE),
            updated_at: OffsetDateTime::UNIX_EPOCH + Duration::HOUR,
            ..created.clone()
        };

        runs.update(&updated).await.unwrap();

        assert_eq!(runs.get(created.id).await, Ok(Some(updated)));
    }
}

#[tokio::test]
async fn runs_are_listed_in_order_and_the_last_ones_and_the_active_ones_apart() {
    let runs = repository(&database().await);
    let first = run(9, 1, REPLIED);
    let last = run(1, 1, REPLIED);
    let going = run(5, 2, AgentRunState::NeedsPermission);
    let of_archived = run(6, 3, REPLIED);
    create_all(&runs, &[first.clone(), going.clone(), last.clone(), of_archived]).await;

    assert_eq!(
        runs.list_by_session(session(1)).await,
        Ok(vec![first, last.clone()])
    );
    assert_eq!(runs.get_last(session(1)).await, Ok(Some(last.clone())));
    assert_eq!(runs.list_active().await, Ok(vec![going.clone()]));
    assert_eq!(runs.list_last().await, Ok(vec![going, last]));
}

/// What a session does after rewinding is what it did before that prompt.
#[tokio::test]
async fn a_prompt_takes_its_run_with_it() {
    let database = database().await;
    let runs = repository(&database);
    let (kept, dropped) = (run(1, 1, REPLIED), run(2, 1, REPLIED));
    create_all(&runs, &[kept.clone(), dropped.clone()]).await;

    messages(&database)
        .delete_from(session(1), dropped.prompt_id)
        .await
        .unwrap();

    assert_eq!(runs.list_by_session(session(1)).await, Ok(vec![kept]));
}

/// Its parent is the one in the lists, and says how both are.
#[tokio::test]
async fn the_run_of_a_subagent_is_only_the_last_of_its_own_session() {
    let database = database().await;
    let subagent = Session {
        parent_id: Some(session(1)),
        ..Session::new(session(4), PROJECT, OffsetDateTime::UNIX_EPOCH)
    };
    let sessions = SqliteSessionRepository::new(SqliteSessionRepositoryDeps {
        database: database.clone(),
    });
    call_of(&database, 4).await;
    sessions.create(&subagent).await.unwrap();
    let runs = repository(&database);
    let of_subagent = run(2, 4, REPLIED);
    create_all(&runs, std::slice::from_ref(&of_subagent)).await;

    let last: Vec<_> = runs.list_last().await.unwrap();

    assert_eq!(last, [run(1, 1, REPLIED)]);
    assert_eq!(runs.get_last(session(4)).await, Ok(Some(of_subagent)));
}

/// Session 1 has a run, with this call.
async fn call_of(database: &Arc<SqliteClient>, number: u128) {
    let run = run(1, 1, REPLIED);
    create_all(&repository(database), std::slice::from_ref(&run)).await;
    let call = ToolCall {
        id: ToolCallId(Uuid::from_u128(number)),
        session_id: run.session_id,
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
}
