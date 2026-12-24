use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ListStashesUseCaseResponse;
use cyrano_application::use_cases::git::MockListStashesUseCase;
use cyrano_domain::entities::{ProjectId, SessionId, Stash};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(list_stashes: MockListStashesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_stashes);
    app
}

fn request() -> ListStashesCommandRequest {
    ListStashesCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
    }
}

#[tokio::test]
async fn the_ui_gets_the_stashes() {
    let mut list_stashes = MockListStashesUseCase::default();
    list_stashes
        .expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ListStashesUseCaseResponse {
                stashes: vec![Stash {
                    id: "stash@{0}".into(),
                    message: "WIP".into(),
                    time: OffsetDateTime::UNIX_EPOCH,
                }],
            })
        });
    let app = app_with(list_stashes);

    let response = list_stashes_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"stashes": [{"id": "stash@{0}", "message": "WIP", "time": "1970-01-01T00:00:00Z"}]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockListStashesUseCase::default());
    for (request, reason) in [
        (
            ListStashesCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            ListStashesCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = list_stashes_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_stashes = MockListStashesUseCase::default();
    list_stashes.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::Unavailable,
            "git failed: not a git repository",
        ))
    });
    let app = app_with(list_stashes);

    let error = list_stashes_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "git failed: not a git repository")
    );
}
