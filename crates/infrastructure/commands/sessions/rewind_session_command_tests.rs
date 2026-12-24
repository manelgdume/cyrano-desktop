use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SessionResponse;
use cyrano_application::response::RewindSessionUseCaseResponse;
use cyrano_application::use_cases::sessions::MockRewindSessionUseCase;
use cyrano_domain::entities::{MessageId, ProjectId, Session, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));
const MESSAGE: MessageId = MessageId(Uuid::from_u128(3));

fn app_with(rewind_session: MockRewindSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(rewind_session);
    app
}

fn request() -> RewindSessionCommandRequest {
    RewindSessionCommandRequest {
        session_id: SESSION.to_string(),
        message_id: MESSAGE.to_string(),
    }
}

fn session() -> Session {
    Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
}

#[tokio::test]
async fn it_goes_back_to_before_the_message_and_gives_its_prompt() {
    let mut rewind_session = MockRewindSessionUseCase::default();
    rewind_session
        .expect_execute()
        .withf(|request| (request.session_id, request.message_id) == (SESSION, MESSAGE))
        .times(1)
        .returning(|_| {
            Ok(RewindSessionUseCaseResponse {
                session: session(),
                prompt: "Fix login".into(),
                files_restored: true,
            })
        });
    let app = app_with(rewind_session);

    let response = rewind_session_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "session": SessionResponse::from(session()),
            "prompt": "Fix login",
            "filesRestored": true,
        })
    );
}

#[tokio::test]
async fn a_session_or_a_message_that_is_not_an_id_is_refused() {
    let app = app_with(MockRewindSessionUseCase::default());
    for (request, reason) in [
        (
            RewindSessionCommandRequest {
                session_id: "nope".into(),
                ..request()
            },
            "invalid session id `nope`",
        ),
        (
            RewindSessionCommandRequest {
                message_id: "nope".into(),
                ..request()
            },
            "invalid message id `nope`",
        ),
    ] {
        let error = rewind_session_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut rewind_session = MockRewindSessionUseCase::default();
    rewind_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "the agent is working")));
    let app = app_with(rewind_session);

    let error = rewind_session_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the agent is working")
    );
}
