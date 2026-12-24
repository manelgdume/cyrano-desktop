use super::*;
use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use cyrano_domain::ports::{MockCurrentTime, MockFileExists, MockGenerateId};
use cyrano_domain::repositories::MockProjectRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const NEW: ProjectId = ProjectId(Uuid::from_u128(1));

/// Adds the folder, on a disk that answers this about it.
async fn run(
    projects: MockProjectRepository,
    file_exists: MockFileExists,
    root_path: &str,
) -> Result<Project, DomainError> {
    let mut ids = MockGenerateId::default();
    ids.expect_execute().return_const(NEW.0);
    let mut clock = MockCurrentTime::default();
    clock.expect_execute().return_const(OffsetDateTime::UNIX_EPOCH);
    let use_case = CreateProjectUseCase::new(CreateProjectUseCaseDeps {
        projects: Arc::new(projects),
        ids: Arc::new(ids),
        clock: Arc::new(clock),
        file_exists: Arc::new(file_exists),
    });
    let response = use_case
        .execute(CreateProjectUseCaseRequest { root_path })
        .await?;
    Ok(response.project)
}

fn stored(list: Vec<Project>) -> MockProjectRepository {
    let mut projects = MockProjectRepository::default();
    projects.expect_list().times(1).return_const(Ok(list));
    projects
}

/// A disk that says this of the folder.
fn disk(folder: &'static str, exists: WorkspaceResult<bool>) -> MockFileExists {
    let mut file_exists = MockFileExists::default();
    file_exists
        .expect_execute()
        .withf(move |path| (path.root, path.path) == (folder, folder))
        .times(1)
        .return_const(exists);
    file_exists
}

fn api() -> Project {
    Project::new(
        NEW,
        "cyrano-api",
        "C:/code/cyrano-api",
        OffsetDateTime::UNIX_EPOCH,
    )
    .unwrap()
}

#[tokio::test]
async fn a_project_takes_its_folders_name_and_keeps_the_path_as_written() {
    let other = Project {
        root_path: "C:/code".into(),
        ..api()
    };
    let mut projects = stored(vec![other]);
    projects
        .expect_save()
        .with(eq(api()))
        .times(1)
        .returning(|_| Ok(()));
    let folder = r"C:\code\cyrano-api";

    let created = run(projects, disk(folder, Ok(true)), folder).await;

    assert_eq!(created, Ok(api()));
}

#[tokio::test]
async fn adding_the_same_folder_again_returns_its_project() {
    let existing = Project {
        id: ProjectId(Uuid::from_u128(2)),
        ..api()
    };
    let projects = stored(vec![existing.clone()]);

    let found = run(projects, MockFileExists::default(), r"C:\Code\Cyrano-API\").await;

    assert_eq!(found, Ok(existing));
}

#[tokio::test]
async fn a_folder_that_is_not_there_is_refused() {
    for exists in [Ok(false), Err(WorkspaceError::io("access denied"))] {
        let file_exists = disk(r"C:\gone", exists.clone());

        let error = run(stored(Vec::new()), file_exists, r"C:\gone")
            .await
            .unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{exists:?}");
        assert!(error.message.contains("does not exist"), "{error}");
    }
}
