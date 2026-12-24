use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::ListProjectsUseCaseResponse;
use cyrano_application::use_cases::projects::MockListProjectsUseCase;
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn app_with(list_projects: MockListProjectsUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(list_projects);
    app
}

fn project() -> Project {
    Project::new(PROJECT, "app", "C:/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

#[tokio::test]
async fn the_ui_gets_the_projects() {
    let mut list_projects = MockListProjectsUseCase::default();
    list_projects.expect_execute().times(1).returning(|| {
        Ok(ListProjectsUseCaseResponse {
            projects: vec![project()],
        })
    });
    let app = app_with(list_projects);

    let response = list_projects_command(app.state()).await.unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({"projects": [{
            "id": PROJECT,
            "name": "app",
            "rootPath": "C:/code/app",
            "createdAt": "1970-01-01T00:00:00Z",
        }]})
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut list_projects = MockListProjectsUseCase::default();
    list_projects
        .expect_execute()
        .times(1)
        .returning(|| Err(DomainError::new(ErrorKind::Unavailable, "the database is locked")));
    let app = app_with(list_projects);

    let error = list_projects_command(app.state()).await.unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::Port, "the database is locked")
    );
}
