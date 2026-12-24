use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::CreatePullRequestUseCaseResponse;
use cyrano_application::use_cases::git::MockCreatePullRequestUseCase;
use cyrano_domain::entities::{ProjectId, PullRequest, SessionId};
use cyrano_domain::value_objects::PullRequestState;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(create_pull_request: MockCreatePullRequestUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(create_pull_request);
    app
}

fn request() -> CreatePullRequestCommandRequest {
    CreatePullRequestCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        title: "Fix login".into(),
        body: "It failed twice.".into(),
    }
}

#[tokio::test]
async fn it_opens_the_pull_request_and_gives_it() {
    let mut create_pull_request = MockCreatePullRequestUseCase::default();
    create_pull_request
        .expect_execute()
        .withf(|request| {
            request.target == TARGET && request.title == "Fix login" && request.body == "It failed twice."
        })
        .times(1)
        .returning(|_| {
            Ok(CreatePullRequestUseCaseResponse {
                pull_request: PullRequest {
                    number: 7,
                    url: "https://git.dev/app/pull/7".into(),
                    title: "Fix login".into(),
                    state: PullRequestState::Open,
                },
            })
        });
    let app = app_with(create_pull_request);

    let response = create_pull_request_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"pullRequest": {
            "number": 7,
            "url": "https://git.dev/app/pull/7",
            "title": "Fix login",
            "state": "open",
        }})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockCreatePullRequestUseCase::default());
    for (request, reason) in [
        (
            CreatePullRequestCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            CreatePullRequestCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = create_pull_request_command(app.state(), request)
            .await
            .unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut create_pull_request = MockCreatePullRequestUseCase::default();
    create_pull_request
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "gh is not installed")));
    let app = app_with(create_pull_request);

    let error = create_pull_request_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "gh is not installed")
    );
}
