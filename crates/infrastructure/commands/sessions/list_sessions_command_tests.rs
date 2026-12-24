use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListSessionsUseCaseResponse;
use cyrano_application::use_cases::sessions::MockListSessionsUseCase;
use cyrano_domain::entities::{
    AgentRun, AgentRunId, MessageId, ProjectId, Session, SessionId, SessionOverview,
};
use cyrano_domain::value_objects::{AgentMode, AgentRunEnd, AgentRunState, Effort, ModelRef};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value, Value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));
const RUN: AgentRunId = AgentRunId(Uuid::from_u128(3));
const PROMPT: MessageId = MessageId(Uuid::from_u128(4));

fn app_with(list_sessions: MockListSessionsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_sessions);
    app
}

/// An agent with everything set.
fn agent() -> Session {
    Session {
        title: "Fix login".into(),
        branch: Some("agent/fix-login".into()),
        base_branch: Some("main".into()),
        worktree_path: Some("C:/worktrees/fix-login".into()),
        agent_mode: AgentMode::Plan,
        model: Some(ModelRef::new("anthropic", "claude-opus-5-5")),
        effort: Some(Effort::High),
        fast: true,
        compact_at: Some(200_000),
        updated_at: OffsetDateTime::UNIX_EPOCH + Duration::DAY,
        ..Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn run(state: AgentRunState) -> AgentRun {
    AgentRun {
        state,
        context_tokens: 42_000,
        ..AgentRun::new(RUN, SESSION, PROMPT, OffsetDateTime::UNIX_EPOCH)
    }
}

/// What the UI gets when this is the only session.
async fn listed(session: Session, last_run: Option<AgentRun>) -> Value {
    let sessions = vec![SessionOverview { session, last_run }];
    let mut list_sessions = MockListSessionsUseCase::default();
    list_sessions
        .expect_execute()
        .times(1)
        .return_once(|| Ok(ListSessionsUseCaseResponse { sessions }));
    let app = app_with(list_sessions);
    let response = list_sessions_command(app.state()).await.unwrap();
    to_value(&response).unwrap()["sessions"][0].clone()
}

#[tokio::test]
async fn the_ui_gets_an_agent_with_all_it_has() {
    let response = listed(agent(), None).await;

    assert_eq!(
        response,
        json!({
            "session": {
                "id": SESSION,
                "projectId": PROJECT,
                "title": "Fix login",
                "branch": "agent/fix-login",
                "baseBranch": "main",
                "worktreePath": "C:/worktrees/fix-login",
                "agentMode": "plan",
                "model": "anthropic/claude-opus-5-5",
                "effort": "high",
                "fast": true,
                "compactAt": 200_000,
                "archived": false,
                "createdAt": "1970-01-01T00:00:00Z",
                "updatedAt": "1970-01-02T00:00:00Z",
            },
            "lastRun": null,
        })
    );
}

#[tokio::test]
async fn the_ui_gets_null_for_what_nobody_picked() {
    let session = Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH);

    let response = listed(session, None).await;

    for field in [
        "branch",
        "baseBranch",
        "worktreePath",
        "model",
        "effort",
        "compactAt",
    ] {
        assert_eq!(response["session"][field], Value::Null, "{field}");
    }
}

#[tokio::test]
async fn the_ui_gets_what_the_agent_did_last() {
    let response = listed(agent(), Some(run(AgentRunState::Running))).await;

    assert_eq!(
        response["lastRun"],
        json!({
            "id": RUN,
            "sessionId": SESSION,
            "promptId": PROMPT,
            "status": "running",
            "end": null,
            "contextTokens": 42_000,
            "updatedAt": "1970-01-01T00:00:00Z",
        })
    );
}

#[tokio::test]
async fn every_state_shows_its_status() {
    for (state, status) in [
        (AgentRunState::Queued, "queued"),
        (AgentRunState::Running, "running"),
        (AgentRunState::NeedsPermission, "needs_permission"),
        (AgentRunState::Ended(AgentRunEnd::ReadyForReview), "done"),
        (AgentRunState::Ended(AgentRunEnd::Replied), "waiting_user"),
        (AgentRunState::Ended(AgentRunEnd::Stopped), "stopped"),
    ] {
        let response = listed(agent(), Some(run(state))).await;

        assert_eq!(response["lastRun"]["status"], status);
    }
}

#[tokio::test]
async fn every_end_has_its_own_name_and_says_why_if_there_is_a_reason() {
    let reason = Some("unsafe".to_string());
    let message = "no key".to_string();
    for (end, expected) in [
        (AgentRunEnd::Replied, json!({"type": "replied"})),
        (AgentRunEnd::ReadyForReview, json!({"type": "ready_for_review"})),
        (AgentRunEnd::PlanPresented, json!({"type": "plan_presented"})),
        (AgentRunEnd::StepLimit, json!({"type": "step_limit"})),
        (AgentRunEnd::OutputLimit, json!({"type": "output_limit"})),
        (
            AgentRunEnd::Declined { reason },
            json!({"type": "declined", "reason": "unsafe"}),
        ),
        (AgentRunEnd::Stopped, json!({"type": "stopped"})),
        (AgentRunEnd::Interrupted, json!({"type": "interrupted"})),
        (
            AgentRunEnd::Failed { message },
            json!({"type": "failed", "message": "no key"}),
        ),
    ] {
        let response = listed(agent(), Some(run(AgentRunState::Ended(end)))).await;

        assert_eq!(response["lastRun"]["end"], expected);
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_sessions = MockListSessionsUseCase::default();
    list_sessions
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(list_sessions);

    let error = list_sessions_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
