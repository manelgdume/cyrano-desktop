use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::terminals::MockCloseTerminalUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::mock_app;
use tauri::Manager;

const TERMINAL: &str = "00000000-0000-0000-0000-000000000001";

fn request(terminal_id: &str) -> CloseTerminalCommandRequest {
    CloseTerminalCommandRequest {
        terminal_id: terminal_id.into(),
    }
}

#[tokio::test]
async fn it_closes_the_terminal_with_that_id() {
    let mut close_terminal = MockCloseTerminalUseCase::default();
    close_terminal
        .expect_execute()
        .withf(|request| request.id.to_string() == TERMINAL)
        .times(1)
        .returning(|_| Ok(()));
    let app = mock_app();
    app.manage(close_terminal);

    let result = close_terminal_command(app.state(), request(TERMINAL)).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = mock_app();
    app.manage(MockCloseTerminalUseCase::default());

    let error = close_terminal_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(error.kind, IpcErrorKind::InvalidInput);
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut close_terminal = MockCloseTerminalUseCase::default();
    close_terminal
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "terminal not found")));
    let app = mock_app();
    app.manage(close_terminal);

    let error = close_terminal_command(app.state(), request(TERMINAL))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "terminal not found")
    );
}
