use super::*;
use crate::ipc::IpcErrorKind;
use crate::response::ProjectResponse;
use cyrano_application::response::CreateProjectUseCaseResponse;
use cyrano_application::use_cases::projects::MockCreateProjectUseCase;
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn app_with(create_project: MockCreateProjectUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(create_project);
    app
}

fn request() -> CreateProjectCommandRequest {
    CreateProjectCommandRequest {
        path: "C:/code/app".into(),
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "C:/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

#[tokio::test]
async fn it_adds_the_folder_and_gives_its_project() {
    let mut create_project = MockCreateProjectUseCase::default();
    create_project
        .expect_execute()
        .withf(|request| request.root_path == "C:/code/app")
        .times(1)
        .returning(|_| Ok(CreateProjectUseCaseResponse { project: project() }));
    let app = app_with(create_project);

    let response = create_project_command(app.state(), request()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"project": ProjectResponse::from(project())})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut create_project = MockCreateProjectUseCase::default();
    create_project.expect_execute().times(1).returning(|_| {
        Err(DomainError::new(
            ErrorKind::InvalidInput,
            "the folder does not exist",
        ))
    });
    let app = app_with(create_project);

    let error = create_project_command(app.state(), request()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "the folder does not exist")
    );
}
