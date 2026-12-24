use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::GetStashUseCaseResponse;
use cyrano_application::use_cases::git::MockGetStashUseCase;
use cyrano_domain::entities::{FileDiff, FilePatch, ProjectId, SessionId};
use cyrano_domain::value_objects::ChangeKind;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(get_stash: MockGetStashUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_stash);
    app
}

fn request() -> GetStashCommandRequest {
    GetStashCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        id: "stash@{0}".into(),
    }
}

#[tokio::test]
async fn the_ui_gets_the_files_of_the_stash() {
    let mut get_stash = MockGetStashUseCase::default();
    get_stash
        .expect_execute()
        .withf(|request| request.target == TARGET && request.id == "stash@{0}")
        .times(1)
        .returning(|_| {
            Ok(GetStashUseCaseResponse {
                files: vec![FilePatch {
                    path: "logo.png".into(),
                    kind: ChangeKind::Added,
                    binary: true,
                    diff: FileDiff::default(),
                }],
            })
        });
    let app = app_with(get_stash);

    let response = get_stash_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"files": [{
            "path": "logo.png",
            "kind": "A",
            "binary": true,
            "diff": {"added": 0, "removed": 0, "hunks": []},
        }]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockGetStashUseCase::default());
    for (request, reason) in [
        (
            GetStashCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            GetStashCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = get_stash_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_stash = MockGetStashUseCase::default();
    get_stash
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "stash not found")));
    let app = app_with(get_stash);

    let error = get_stash_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "stash not found")
    );
}
