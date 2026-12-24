use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::terminals::MockResizeTerminalUseCase;
use cyrano_domain::entities::TerminalId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));

fn app_with(resize_terminal: MockResizeTerminalUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(resize_terminal);
    app
}

fn request(terminal_id: &str) -> ResizeTerminalCommandRequest {
    ResizeTerminalCommandRequest {
        terminal_id: terminal_id.into(),
        cols: 80,
        rows: 24,
    }
}

#[tokio::test]
async fn it_gives_the_terminal_that_size() {
    let mut resize_terminal = MockResizeTerminalUseCase::default();
    resize_terminal
        .expect_execute()
        .withf(|request| {
            *request
                == ResizeTerminalUseCaseRequest {
                    id: TERMINAL,
                    cols: 80,
                    rows: 24,
                }
        })
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(resize_terminal);

    let result = resize_terminal_command(app.state(), request(&TERMINAL.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockResizeTerminalUseCase::default());

    let error = resize_terminal_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid terminal id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut resize_terminal = MockResizeTerminalUseCase::default();
    resize_terminal
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "the terminal is closed")));
    let app = app_with(resize_terminal);

    let error = resize_terminal_command(app.state(), request(&TERMINAL.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "the terminal is closed")
    );
}
