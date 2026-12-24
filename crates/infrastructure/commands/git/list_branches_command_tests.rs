use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListBranchesUseCaseResponse;
use cyrano_application::use_cases::git::MockListBranchesUseCase;
use cyrano_domain::entities::{Branch, ProjectId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn app_with(list_branches: MockListBranchesUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_branches);
    app
}

fn request(project_id: &str) -> ListBranchesCommandRequest {
    ListBranchesCommandRequest {
        project_id: project_id.into(),
    }
}

#[tokio::test]
async fn the_ui_gets_the_branches_of_the_project() {
    let mut list_branches = MockListBranchesUseCase::default();
    list_branches
        .expect_execute()
        .withf(|request| request.project_id == PROJECT)
        .times(1)
        .returning(|_| {
            Ok(ListBranchesUseCaseResponse {
                branches: vec![
                    Branch {
                        name: "main".into(),
                        current: true,
                        remote: false,
                    },
                    Branch {
                        name: "origin/main".into(),
                        current: false,
                        remote: true,
                    },
                ],
            })
        });
    let app = app_with(list_branches);

    let response = list_branches_command(app.state(), request(&PROJECT.to_string()))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"branches": [
            {"name": "main", "current": true, "remote": false},
            {"name": "origin/main", "current": false, "remote": true},
        ]})
    );
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockListBranchesUseCase::default());

    let error = list_branches_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid project id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_branches = MockListBranchesUseCase::default();
    list_branches
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "project not found")));
    let app = app_with(list_branches);

    let error = list_branches_command(app.state(), request(&PROJECT.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "project not found")
    );
}
