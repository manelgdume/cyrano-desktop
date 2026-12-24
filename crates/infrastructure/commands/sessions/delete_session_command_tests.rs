use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::sessions::MockDeleteSessionUseCase;
use cyrano_domain::entities::SessionId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

fn app_with(delete_session: MockDeleteSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(delete_session);
    app
}

fn request(session_id: &str) -> DeleteSessionCommandRequest {
    DeleteSessionCommandRequest {
        session_id: session_id.into(),
    }
}

#[tokio::test]
async fn it_deletes_the_session_with_that_id() {
    let mut delete_session = MockDeleteSessionUseCase::default();
    delete_session
        .expect_execute()
        .withf(|request| request.id == SESSION)
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(delete_session);

    let result = delete_session_command(app.state(), request(&SESSION.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockDeleteSessionUseCase::default());

    let error = delete_session_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid session id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut delete_session = MockDeleteSessionUseCase::default();
    delete_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(delete_session);

    let error = delete_session_command(app.state(), request(&SESSION.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
