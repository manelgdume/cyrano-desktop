use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::sessions::MockArchiveSessionUseCase;
use cyrano_domain::entities::SessionId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

fn app_with(archive_session: MockArchiveSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(archive_session);
    app
}

fn request(session_id: &str) -> ArchiveSessionCommandRequest {
    ArchiveSessionCommandRequest {
        session_id: session_id.into(),
    }
}

#[tokio::test]
async fn it_archives_the_session_with_that_id() {
    let mut archive_session = MockArchiveSessionUseCase::default();
    archive_session
        .expect_execute()
        .withf(|request| request.id == SESSION)
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(archive_session);

    let result = archive_session_command(app.state(), request(&SESSION.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockArchiveSessionUseCase::default());

    let error = archive_session_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid session id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut archive_session = MockArchiveSessionUseCase::default();
    archive_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "the agent is working")));
    let app = app_with(archive_session);

    let error = archive_session_command(app.state(), request(&SESSION.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the agent is working")
    );
}
