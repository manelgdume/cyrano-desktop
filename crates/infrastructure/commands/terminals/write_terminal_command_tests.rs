use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::terminals::MockWriteTerminalUseCase;
use cyrano_domain::entities::TerminalId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));

fn app_with(write_terminal: MockWriteTerminalUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(write_terminal);
    app
}

fn request(terminal_id: &str) -> WriteTerminalCommandRequest {
    WriteTerminalCommandRequest {
        terminal_id: terminal_id.into(),
        data: "ls\r".into(),
    }
}

#[tokio::test]
async fn it_writes_what_was_typed_as_it_is() {
    let mut write_terminal = MockWriteTerminalUseCase::default();
    write_terminal
        .expect_execute()
        .withf(|request| request.id == TERMINAL && request.data == "ls\r")
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(write_terminal);

    let result = write_terminal_command(app.state(), request(&TERMINAL.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockWriteTerminalUseCase::default());

    let error = write_terminal_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid terminal id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut write_terminal = MockWriteTerminalUseCase::default();
    write_terminal
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "the terminal is closed")));
    let app = app_with(write_terminal);

    let error = write_terminal_command(app.state(), request(&TERMINAL.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "the terminal is closed")
    );
}
