use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ListTagsUseCaseResponse;
use cyrano_application::use_cases::git::MockListTagsUseCase;
use cyrano_domain::entities::{ProjectId, SessionId, Tag};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(list_tags: MockListTagsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_tags);
    app
}

fn request() -> ListTagsCommandRequest {
    ListTagsCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        remote: None,
    }
}

#[tokio::test]
async fn the_ui_gets_the_tags_here_or_on_a_remote() {
    for remote in [None, Some("origin".to_string())] {
        let expected = remote.clone();
        let mut list_tags = MockListTagsUseCase::default();
        list_tags
            .expect_execute()
            .withf(move |request| request.target == TARGET && request.remote == expected)
            .times(1)
            .returning(|_| {
                let tag = Tag {
                    name: "v1".into(),
                    summary: "First release".into(),
                };
                Ok(ListTagsUseCaseResponse { tags: vec![tag] })
            });
        let app = app_with(list_tags);
        let request = ListTagsCommandRequest {
            remote: remote.clone(),
            ..request()
        };

        let response = list_tags_command(app.state(), request).await.unwrap();

        assert_eq!(
            to_value(&response).unwrap(),
            json!({"tags": [{"name": "v1", "summary": "First release"}]}),
            "{remote:?}"
        );
    }
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockListTagsUseCase::default());
    for (request, reason) in [
        (
            ListTagsCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            ListTagsCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = list_tags_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_tags = MockListTagsUseCase::default();
    list_tags
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Unavailable, "git failed: no network")));
    let app = app_with(list_tags);

    let error = list_tags_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: no network")
    );
}
