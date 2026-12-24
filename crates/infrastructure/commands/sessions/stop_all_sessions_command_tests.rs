use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::StopAllSessionsUseCaseResponse;
use cyrano_application::use_cases::sessions::MockStopAllSessionsUseCase;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};

fn app_with(stop_all_sessions: MockStopAllSessionsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(stop_all_sessions);
    app
}

#[tokio::test]
async fn the_ui_gets_how_many_were_stopped() {
    let mut stop_all_sessions = MockStopAllSessionsUseCase::default();
    stop_all_sessions
        .expect_execute()
        .times(1)
        .returning(|| Ok(StopAllSessionsUseCaseResponse { stopped: 3 }));
    let app = app_with(stop_all_sessions);

    let response = stop_all_sessions_command(app.state()).await.unwrap();

    assert_eq!(to_value(&response).unwrap(), json!({"stopped": 3}));
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut stop_all_sessions = MockStopAllSessionsUseCase::default();
    stop_all_sessions
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(stop_all_sessions);

    let error = stop_all_sessions_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
