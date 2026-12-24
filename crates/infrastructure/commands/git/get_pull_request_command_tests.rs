use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetPullRequestUseCaseResponse;
use cyrano_application::use_cases::git::MockGetPullRequestUseCase;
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

fn app_with(get_pull_request: MockGetPullRequestUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_pull_request);
    app
}

fn request() -> GetPullRequestCommandRequest {
    GetPullRequestCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

fn pull_request(state: PullRequestState) -> PullRequest {
    PullRequest {
        number: 7,
        url: "https://git.dev/app/pull/7".into(),
        title: "Fix login".into(),
        state,
    }
}

#[tokio::test]
async fn the_ui_gets_the_pull_request_of_the_branch_in_any_state() {
    for (state, expected) in [
        (PullRequestState::Open, "open"),
        (PullRequestState::Draft, "draft"),
        (PullRequestState::Merged, "merged"),
        (PullRequestState::Closed, "closed"),
    ] {
        let mut get_pull_request = MockGetPullRequestUseCase::default();
        get_pull_request
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .returning(move |_| {
                Ok(GetPullRequestUseCaseResponse {
                    pull_request: Some(pull_request(state)),
                })
            });
        let app = app_with(get_pull_request);

        let response = get_pull_request_command(app.state(), request()).await.unwrap();

        assert_eq!(
            to_value(&response).unwrap(),
            json!({"pullRequest": {
                "number": 7,
                "url": "https://git.dev/app/pull/7",
                "title": "Fix login",
                "state": expected,
            }})
        );
    }
}

#[tokio::test]
async fn a_branch_without_one_gives_nothing() {
    let mut get_pull_request = MockGetPullRequestUseCase::default();
    get_pull_request
        .expect_execute()
        .times(1)
        .returning(|_| Ok(GetPullRequestUseCaseResponse { pull_request: None }));
    let app = app_with(get_pull_request);

    let response = get_pull_request_command(app.state(), request()).await.unwrap();

    assert_eq!(to_value(&response).unwrap(), json!({"pullRequest": null}));
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetPullRequestUseCase::default());
    for (request, reason) in [
        (
            GetPullRequestCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetPullRequestCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_pull_request_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_pull_request = MockGetPullRequestUseCase::default();
    get_pull_request
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "gh is not signed in")));
    let app = app_with(get_pull_request);

    let error = get_pull_request_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "gh is not signed in")
    );
}
