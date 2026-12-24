use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ListRemotesUseCaseResponse;
use cyrano_application::use_cases::git::MockListRemotesUseCase;
use cyrano_domain::entities::{ProjectId, Remote, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(list_remotes: MockListRemotesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_remotes);
    app
}

fn request() -> ListRemotesCommandRequest {
    ListRemotesCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

#[tokio::test]
async fn the_ui_gets_the_remotes() {
    let mut list_remotes = MockListRemotesUseCase::default();
    list_remotes
        .expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ListRemotesUseCaseResponse {
                remotes: vec![Remote {
                    name: "origin".into(),
                    url: "https://git.dev/app".into(),
                }],
            })
        });
    let app = app_with(list_remotes);

    let response = list_remotes_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"remotes": [{"name": "origin", "url": "https://git.dev/app"}]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockListRemotesUseCase::default());
    for (request, reason) in [
        (
            ListRemotesCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            ListRemotesCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = list_remotes_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_remotes = MockListRemotesUseCase::default();
    list_remotes.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "git failed: not a git repository",
        ))
    });
    let app = app_with(list_remotes);

    let error = list_remotes_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: not a git repository")
    );
}
