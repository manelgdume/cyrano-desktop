use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::ProjectId;
use cyrano_domain::ports::MockIsRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: None,
};

/// `TARGET` is in `/code/app`.
fn found_dir() -> MockResolveGitDirService {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveGitDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    dir
}

async fn resolve(
    dir: MockResolveGitDirService,
    is_repository: MockIsRepository,
) -> Result<String, DomainError> {
    let service = ResolveRepoDirService::new(ResolveRepoDirServiceDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(is_repository),
    });
    let response = service
        .execute(ResolveRepoDirServiceRequest { target: TARGET })
        .await?;
    Ok(response.dir)
}

#[tokio::test]
async fn it_is_the_folder_of_the_target() {
    let mut is_repository = MockIsRepository::default();
    is_repository
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(true));

    let dir = resolve(found_dir(), is_repository).await;

    assert_eq!(dir.as_deref(), Ok("/code/app"));
}

#[tokio::test]
async fn a_folder_that_is_not_a_repository_is_refused() {
    let mut is_repository = MockIsRepository::default();
    is_repository.expect_execute().times(1).returning(|_| Ok(false));

    let error = resolve(found_dir(), is_repository).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error.message.contains("this folder is not a git repository"),
        "{error}"
    );
}

#[tokio::test]
async fn a_target_that_does_not_exist_is_not_looked_at() {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));

    let error = resolve(dir, MockIsRepository::default()).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
