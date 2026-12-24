use super::*;
use crate::ipc::IpcErrorKind;
use crate::request::NewAttachmentRequest;
use cyrano_application::response::SendMessageUseCaseResponse;
use cyrano_application::use_cases::sessions::MockSendMessageUseCase;
use cyrano_domain::entities::{Message, MessageId, NewAttachment, SessionId};
use cyrano_domain::value_objects::{Block, Role};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

fn app_with(send_message: MockSendMessageUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(send_message);
    app
}

/// With `hello` in a text file.
fn request() -> SendMessageCommandRequest {
    SendMessageCommandRequest {
        session_id: SESSION.to_string(),
        text: "Read this".into(),
        attachments: vec![attachment("aGVsbG8=")],
    }
}

fn attachment(data: &str) -> NewAttachmentRequest {
    NewAttachmentRequest {
        name: "notes.txt".into(),
        data: data.into(),
    }
}

fn message() -> Message {
    Message {
        id: MessageId(Uuid::from_u128(2)),
        session_id: SESSION,
        role: Role::User,
        blocks: vec![Block::Text {
            text: "Read this".into(),
        }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

#[tokio::test]
async fn it_sends_the_text_with_the_files_decoded_and_gives_the_message() {
    let mut send_message = MockSendMessageUseCase::default();
    send_message
        .expect_execute()
        .withf(|request| {
            let notes = NewAttachment {
                name: "notes.txt".into(),
                data: b"hello".to_vec(),
            };
            request.session_id == SESSION && request.text == "Read this" && request.attachments == [notes]
        })
        .times(1)
        .returning(|_| Ok(SendMessageUseCaseResponse { message: message() }));
    let app = app_with(send_message);

    let response = send_message_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"message": {
            "id": message().id,
            "sessionId": SESSION,
            "role": "user",
            "blocks": [{"type": "text", "text": "Read this"}],
            "model": null,
            "createdAt": "1970-01-01T00:00:00Z",
        }})
    );
}

#[tokio::test]
async fn a_session_that_is_not_an_id_or_a_file_that_is_not_base64_is_refused() {
    let app = app_with(MockSendMessageUseCase::default());
    for (request, reason) in [
        (
            SendMessageCommandRequest {
                session_id: "nope".into(),
                ..request()
            },
            "invalid session id `nope`",
        ),
        (
            SendMessageCommandRequest {
                attachments: vec![attachment("aGVsbG8="), attachment("not base64")],
                ..request()
            },
            "`notes.txt` is not valid base64",
        ),
    ] {
        let error = send_message_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut send_message = MockSendMessageUseCase::default();
    send_message
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "the agent is working")));
    let app = app_with(send_message);

    let error = send_message_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the agent is working")
    );
}
