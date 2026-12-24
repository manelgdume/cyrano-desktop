use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListRewindFilesUseCaseResponse;
use cyrano_application::use_cases::sessions::MockListRewindFilesUseCase;
use cyrano_domain::entities::{MessageId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const MESSAGE: MessageId = MessageId(Uuid::from_u128(3));

fn app_with(list_rewind_files: MockListRewindFilesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_rewind_files);
    app
}

fn request() -> ListRewindFilesCommandRequest {
    ListRewindFilesCommandRequest {
        session_id: SESSION.to_string(),
        message_id: MESSAGE.to_string(),
    }
}

#[tokio::test]
async fn the_ui_gets_the_files_that_go_back() {
    let mut list_rewind_files = MockListRewindFilesUseCase::default();
    list_rewind_files
        .expect_execute()
        .withf(|request| (request.session_id, request.message_id) == (SESSION, MESSAGE))
        .times(1)
        .returning(|_| {
            Ok(ListRewindFilesUseCaseResponse {
                restored: vec!["a.rs".into(), "b.rs".into()],
                edited_by_others: vec!["b.rs".into()],
            })
        });
    let app = app_with(list_rewind_files);

    let response = list_rewind_files_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "restored": ["a.rs", "b.rs"],
            "editedByOthers": ["b.rs"],
        })
    );
}

#[tokio::test]
async fn a_session_or_a_message_that_is_not_an_id_is_refused() {
    let app = app_with(MockListRewindFilesUseCase::default());
    for (request, reason) in [
        (
            ListRewindFilesCommandRequest {
                session_id: "nope".into(),
                ..request()
            },
            "invalid session id `nope`",
        ),
        (
            ListRewindFilesCommandRequest {
                message_id: "nope".into(),
                ..request()
            },
            "invalid message id `nope`",
        ),
    ] {
        let error = list_rewind_files_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_rewind_files = MockListRewindFilesUseCase::default();
    list_rewind_files
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "the agent is working")));
    let app = app_with(list_rewind_files);

    let error = list_rewind_files_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the agent is working")
    );
}
