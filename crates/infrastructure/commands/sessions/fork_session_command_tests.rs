use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::SessionResponse;
use cyrano_application::response::ForkSessionUseCaseResponse;
use cyrano_application::use_cases::sessions::MockForkSessionUseCase;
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

fn app_with(fork_session: MockForkSessionUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(fork_session);
    app
}

fn request() -> ForkSessionCommandRequest {
    ForkSessionCommandRequest {
        session_id: SESSION.to_string(),
        message_id: Some(MESSAGE.to_string()),
    }
}

fn session() -> Session {
    Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
}

#[tokio::test]
async fn it_forks_before_that_message_and_gives_the_new_session() {
    let mut fork_session = MockForkSessionUseCase::default();
    fork_session
        .expect_execute()
        .withf(|request| (request.session_id, request.message_id) == (SESSION, Some(MESSAGE)))
        .times(1)
        .returning(|_| {
            Ok(ForkSessionUseCaseResponse {
                session: session(),
                prompt: Some("Fix login".into()),
                files_copied: true,
            })
        });
    let app = app_with(fork_session);

    let response = fork_session_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "session": SessionResponse::from(session()),
            "prompt": "Fix login",
            "filesCopied": true,
        })
    );
}

#[tokio::test]
async fn without_a_message_the_whole_conversation_is_forked() {
    let mut fork_session = MockForkSessionUseCase::default();
    fork_session
        .expect_execute()
        .withf(|request| (request.session_id, request.message_id) == (SESSION, None))
        .times(1)
        .returning(|_| {
            Ok(ForkSessionUseCaseResponse {
                session: session(),
                prompt: None,
                files_copied: false,
            })
        });
    let app = app_with(fork_session);

    let response = fork_session_command(
        app.state(),
        ForkSessionCommandRequest {
            message_id: None,
            ..request()
        },
    )
    .await
    .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "session": SessionResponse::from(session()),
            "prompt": null,
            "filesCopied": false,
        })
    );
}

#[tokio::test]
async fn a_session_or_a_message_that_is_not_an_id_is_refused() {
    let app = app_with(MockForkSessionUseCase::default());
    for (request, reason) in [
        (
            ForkSessionCommandRequest {
                session_id: "nope".into(),
                ..request()
            },
            "invalid session id `nope`",
        ),
        (
            ForkSessionCommandRequest {
                message_id: Some("nope".into()),
                ..request()
            },
            "invalid message id `nope`",
        ),
    ] {
        let error = fork_session_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut fork_session = MockForkSessionUseCase::default();
    fork_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "the agent is working")));
    let app = app_with(fork_session);

    let error = fork_session_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "the agent is working")
    );
}
