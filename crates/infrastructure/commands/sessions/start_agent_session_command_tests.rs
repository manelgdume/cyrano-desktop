use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SessionResponse;
use cyrano_application::response::StartAgentSessionUseCaseResponse;
use cyrano_application::use_cases::sessions::MockStartAgentSessionUseCase;
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(start_agent_session: MockStartAgentSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(start_agent_session);
    app
}

fn request() -> StartAgentSessionCommandRequest {
    StartAgentSessionCommandRequest {
        project_id: PROJECT.to_string(),
        title: Some("Fix login".into()),
        base_branch: Some("dev".into()),
    }
}

fn session() -> Session {
    Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
}

#[tokio::test]
async fn it_starts_an_agent_in_the_project_and_gives_its_session() {
    let mut start_agent_session = MockStartAgentSessionUseCase::default();
    start_agent_session
        .expect_execute()
        .withf(|request| {
            (
                request.project_id,
                request.title.as_deref(),
                request.base_branch.as_deref(),
            ) == (PROJECT, Some("Fix login"), Some("dev"))
        })
        .times(1)
        .returning(|_| Ok(StartAgentSessionUseCaseResponse { session: session() }));
    let app = app_with(start_agent_session);

    let response = start_agent_session_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"session": SessionResponse::from(session())})
    );
}

#[tokio::test]
async fn the_title_and_the_branch_can_be_left_out() {
    let mut start_agent_session = MockStartAgentSessionUseCase::default();
    start_agent_session
        .expect_execute()
        .withf(|request| {
            (
                request.project_id,
                request.title.as_deref(),
                request.base_branch.as_deref(),
            ) == (PROJECT, None, None)
        })
        .times(1)
        .returning(|_| Ok(StartAgentSessionUseCaseResponse { session: session() }));
    let app = app_with(start_agent_session);

    let result = start_agent_session_command(
        app.state(),
        StartAgentSessionCommandRequest {
            title: None,
            base_branch: None,
            ..request()
        },
    )
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockStartAgentSessionUseCase::default());

    let error = start_agent_session_command(
        app.state(),
        StartAgentSessionCommandRequest {
            project_id: "nope".into(),
            ..request()
        },
    )
    .await
    .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid project id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut start_agent_session = MockStartAgentSessionUseCase::default();
    start_agent_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "project not found")));
    let app = app_with(start_agent_session);

    let error = start_agent_session_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "project not found")
    );
}
