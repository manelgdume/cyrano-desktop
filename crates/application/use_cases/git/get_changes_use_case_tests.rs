use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::ports::{MockGetRepoStatus, MockIsRepository};
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// The status of `TARGET`, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, get_status: MockGetRepoStatus) -> Option<RepoStatus> {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| request.target == TARGET)
        .times(1)
        .returning(|_| {
            Ok(ResolveGitDirServiceResponse {
                dir: "/code/app".into(),
            })
        });
    let mut repository = MockIsRepository::default();
    repository
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(move |_| Ok(is_repository));
    let use_case = GetChangesUseCase::new(GetChangesUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        get_status: Arc::new(get_status),
    });
    let request = GetChangesUseCaseRequest { target: TARGET };
    use_case.execute(request).await.unwrap().status
}

#[tokio::test]
async fn it_is_the_status_of_the_repository() {
    let expected = RepoStatus {
        branch: Some("main".into()),
        ..RepoStatus::default()
    };
    let mut get_status = MockGetRepoStatus::default();
    get_status
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .return_const(Ok(expected.clone()));

    let status = run(true, get_status).await;

    assert_eq!(status, Some(expected));
}

#[tokio::test]
async fn outside_a_repository_there_is_no_status() {
    let status = run(false, MockGetRepoStatus::default()).await;

    assert_eq!(status, None);
}
