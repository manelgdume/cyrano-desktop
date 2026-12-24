use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::TerminalResponse;
use cyrano_application::response::OpenTerminalUseCaseResponse;
use cyrano_application::use_cases::terminals::MockOpenTerminalUseCase;
use cyrano_domain::entities::{ProjectId, SessionId, Terminal, TerminalId, TerminalState};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(3));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(open_terminal: MockOpenTerminalUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(open_terminal);
    app
}

fn request() -> OpenTerminalCommandRequest {
    OpenTerminalCommandRequest {
        project_id: PROJECT.to_string(),
        in_session: None,
        cols: 80,
        rows: 24,
    }
}

fn terminal() -> TerminalState {
    TerminalState {
        terminal: Terminal {
            id: TERMINAL,
            project_id: PROJECT,
            title: "bash".into(),
            branch: None,
            cwd: "/code/app".into(),
            created_at: OffsetDateTime::UNIX_EPOCH,
        },
        is_open: true,
    }
}

#[tokio::test]
async fn it_opens_a_terminal_of_that_size_in_the_project_and_gives_it() {
    let mut open_terminal = MockOpenTerminalUseCase::default();
    open_terminal
        .expect_execute()
        .withf(|request| {
            (request.project_id, request.in_session, request.cols, request.rows) == (PROJECT, None, 80, 24)
        })
        .times(1)
        .returning(|_| Ok(OpenTerminalUseCaseResponse { terminal: terminal() }));
    let app = app_with(open_terminal);

    let response = open_terminal_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"terminal": TerminalResponse::from(terminal())})
    );
}

#[tokio::test]
async fn it_can_open_in_the_worktree_of_a_session() {
    let mut open_terminal = MockOpenTerminalUseCase::default();
    open_terminal
        .expect_execute()
        .withf(|request| request.in_session == Some(SESSION))
        .times(1)
        .returning(|_| Ok(OpenTerminalUseCaseResponse { terminal: terminal() }));
    let app = app_with(open_terminal);

    let result = open_terminal_command(
        app.state(),
        OpenTerminalCommandRequest {
            in_session: Some(SESSION.to_string()),
            ..request()
        },
    )
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockOpenTerminalUseCase::default());
    for (request, reason) in [
        (
            OpenTerminalCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            OpenTerminalCommandRequest {
                in_session: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = open_terminal_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut open_terminal = MockOpenTerminalUseCase::default();
    open_terminal.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "the shell did not start",
        ))
    });
    let app = app_with(open_terminal);

    let error = open_terminal_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the shell did not start")
    );
}
