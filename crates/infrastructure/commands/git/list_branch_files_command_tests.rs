use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::request::GitTarget;
use cyrano_application::response::ListBranchFilesUseCaseResponse;
use cyrano_application::use_cases::git::MockListBranchFilesUseCase;
use cyrano_domain::entities::{ProjectId, SessionId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

fn app_with(list_branch_files: MockListBranchFilesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_branch_files);
    app
}

fn request() -> ListBranchFilesCommandRequest {
    ListBranchFilesCommandRequest {
        project_id: TARGET.project_id.to_string(),
        session_id: TARGET.session_id.map(|id| id.to_string()),
        branch: "develop".into(),
    }
}

#[tokio::test]
async fn the_ui_gets_the_paths_of_the_files() {
    let mut list_branch_files = MockListBranchFilesUseCase::default();
    list_branch_files
        .expect_execute()
        .withf(|request| request.target == TARGET && request.branch == "develop")
        .times(1)
        .returning(|_| {
            Ok(ListBranchFilesUseCaseResponse {
                files: vec!["Cargo.toml".into(), "src/main.rs".into()],
            })
        });
    let app = app_with(list_branch_files);

    let response = list_branch_files_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"files": ["Cargo.toml", "src/main.rs"]})
    );
}

#[tokio::test]
async fn a_project_or_a_session_that_is_not_an_id_is_refused() {
    let app = app_with(MockListBranchFilesUseCase::default());
    for (request, reason) in [
        (
            ListBranchFilesCommandRequest {
                project_id: "nope".into(),
                ..request()
            },
            "invalid project id `nope`",
        ),
        (
            ListBranchFilesCommandRequest {
                session_id: Some("nope".into()),
                ..request()
            },
            "invalid session id `nope`",
        ),
    ] {
        let error = list_branch_files_command(app.state(), request).await.unwrap_err();

        assert_eq!(
            (error.kind, error.message.as_str()),
            (IpcErrorKind::InvalidInput, reason)
        );
    }
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_branch_files = MockListBranchFilesUseCase::default();
    list_branch_files
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(list_branch_files);

    let error = list_branch_files_command(app.state(), request())
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
