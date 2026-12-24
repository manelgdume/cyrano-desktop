use super::*;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{Branch, ProjectId};
use cyrano_domain::ports::{MockIsRepository, MockListBranches};
use mockall::predicate::eq;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));

/// The branches of `PROJECT`, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, list_branches: MockListBranches) -> Vec<Branch> {
    let mut dir = MockResolveGitDirService::default();
    dir.expect_execute()
        .withf(|request| (request.target.project_id, request.target.session_id) == (PROJECT, None))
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
    let use_case = ListBranchesUseCase::new(ListBranchesUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        list_branches: Arc::new(list_branches),
    });
    let request = ListBranchesUseCaseRequest { project_id: PROJECT };
    use_case.execute(request).await.unwrap().branches
}

fn main_branch() -> Branch {
    Branch {
        name: "main".into(),
        current: true,
        remote: false,
    }
}

#[tokio::test]
async fn they_are_the_ones_of_the_repository() {
    let mut list_branches = MockListBranches::default();
    list_branches
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(vec![main_branch()]));

    let branches = run(true, list_branches).await;

    assert_eq!(branches, [main_branch()]);
}

#[tokio::test]
async fn outside_a_repository_there_are_none() {
    let branches = run(false, MockListBranches::default()).await;

    assert_eq!(branches, []);
}
