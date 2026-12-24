use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::TerminalResponse;
use cyrano_application::response::ReopenTerminalUseCaseResponse;
use cyrano_application::use_cases::terminals::MockReopenTerminalUseCase;
use cyrano_domain::entities::{ProjectId, Terminal, TerminalId, TerminalState};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));

fn app_with(reopen_terminal: MockReopenTerminalUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(reopen_terminal);
    app
}

fn request(terminal_id: &str) -> ReopenTerminalCommandRequest {
    ReopenTerminalCommandRequest {
        terminal_id: terminal_id.into(),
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
async fn it_reopens_the_terminal_with_that_size_and_gives_it() {
    let mut reopen_terminal = MockReopenTerminalUseCase::default();
    reopen_terminal
        .expect_execute()
        .withf(|request| {
            *request
                == ReopenTerminalUseCaseRequest {
                    id: TERMINAL,
                    cols: 80,
                    rows: 24,
                }
        })
        .times(1)
        .returning(|_| Ok(ReopenTerminalUseCaseResponse { terminal: terminal() }));
    let app = app_with(reopen_terminal);

    let response = reopen_terminal_command(app.state(), request(&TERMINAL.to_string()))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"terminal": TerminalResponse::from(terminal())})
    );
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockReopenTerminalUseCase::default());

    let error = reopen_terminal_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid terminal id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut reopen_terminal = MockReopenTerminalUseCase::default();
    reopen_terminal
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "terminal not found")));
    let app = app_with(reopen_terminal);

    let error = reopen_terminal_command(app.state(), request(&TERMINAL.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "terminal not found")
    );
}
