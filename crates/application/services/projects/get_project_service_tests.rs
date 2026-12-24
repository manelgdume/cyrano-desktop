use super::*;
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockProjectRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

async fn get(projects: MockProjectRepository) -> Result<Project, DomainError> {
    let service = GetProjectService::new(GetProjectServiceDeps {
        projects: Arc::new(projects),
    });
    let response = service.execute(GetProjectServiceRequest { id: PROJECT }).await?;
    Ok(response.project)
}

#[tokio::test]
async fn it_gives_the_project() {
    let mut projects = MockProjectRepository::default();
    projects
        .expect_get()
        .with(eq(PROJECT))
        .times(1)
        .returning(|_| Ok(Some(project())));

    let found = get(projects).await;

    assert_eq!(found, Ok(project()));
}

#[tokio::test]
async fn one_that_does_not_exist_is_not_found() {
    let mut projects = MockProjectRepository::default();
    projects.expect_get().times(1).returning(|_| Ok(None));

    let error = get(projects).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut projects = MockProjectRepository::default();
    projects
        .expect_get()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = get(projects).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
