use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::GetAttachmentUseCaseResponse;
use cyrano_application::use_cases::sessions::MockGetAttachmentUseCase;
use cyrano_domain::entities::{AttachmentId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const ATTACHMENT: AttachmentId = AttachmentId(Uuid::from_u128(2));

fn app_with(get_attachment: MockGetAttachmentUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_attachment);
    app
}

fn request() -> GetAttachmentCommandRequest {
    GetAttachmentCommandRequest {
        session_id: SESSION.to_string(),
        attachment_id: ATTACHMENT.to_string(),
    }
}

#[tokio::test]
async fn the_ui_gets_the_contents_in_base64() {
    let mut get_attachment = MockGetAttachmentUseCase::default();
    get_attachment
        .expect_execute()
        .withf(|request| (request.session_id, request.attachment_id) == (SESSION, ATTACHMENT))
        .times(1)
        .returning(|_| {
            Ok(GetAttachmentUseCaseResponse {
                data: b"hello".to_vec(),
            })
        });
    let app = app_with(get_attachment);

    let response = get_attachment_command(app.state(), request()).await.unwrap();

    assert_eq!(to_value(&response).unwrap(), json!({"data": "aGVsbG8="}));
}

#[tokio::test]
async fn a_session_or_an_attachment_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetAttachmentUseCase::default());
    for (request, reason) in [
        (
            GetAttachmentCommandRequest {
                session_id: "nope".into(),
                ..request()
            },
            "invalid session id `nope`",
        ),
        (
            GetAttachmentCommandRequest {
                attachment_id: "nope".into(),
                ..request()
            },
            "invalid attachment id `nope`",
        ),
    ] {
        let error = get_attachment_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_attachment = MockGetAttachmentUseCase::default();
    get_attachment
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "attachment not found")));
    let app = app_with(get_attachment);

    let error = get_attachment_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "attachment not found")
    );
}
