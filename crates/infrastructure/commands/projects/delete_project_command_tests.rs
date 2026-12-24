use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::use_cases::projects::MockDeleteProjectUseCase;
use cyrano_domain::entities::ProjectId;
use cyrano_shared::errors::{DomainError, ErrorKind};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn app_with(delete_project: MockDeleteProjectUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(delete_project);
    app
}

fn request(project_id: &str) -> DeleteProjectCommandRequest {
    DeleteProjectCommandRequest {
        project_id: project_id.into(),
    }
}

#[tokio::test]
async fn it_deletes_the_project_with_that_id() {
    let mut delete_project = MockDeleteProjectUseCase::default();
    delete_project
        .expect_execute()
        .withf(|request| request.id == PROJECT)
        .times(1)
        .returning(|_| Ok(()));
    let app = app_with(delete_project);

    let result = delete_project_command(app.state(), request(&PROJECT.to_string())).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockDeleteProjectUseCase::default());

    let error = delete_project_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid project id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut delete_project = MockDeleteProjectUseCase::default();
    delete_project
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::Conflict, "an agent is working there")));
    let app = app_with(delete_project);

    let error = delete_project_command(app.state(), request(&PROJECT.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Conflict, "an agent is working there")
    );
}
