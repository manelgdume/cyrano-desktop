use super::*;
use crate::request::GitTarget;
use crate::response::{ListRepoWorktreesServiceResponse, RepoWorktree, ResolveGitDirServiceResponse};
use crate::services::{MockListRepoWorktreesService, MockResolveGitDirService};
use cyrano_domain::entities::{ProjectId, SessionId, Worktree};
use cyrano_domain::ports::MockIsRepository;
use mockall::predicate::eq;
use uuid::Uuid;

const AGENT: SessionId = SessionId(Uuid::from_u128(2));
const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(AGENT),
};

/// What `TARGET` has, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, list: MockListRepoWorktreesService) -> Vec<RepoWorktree> {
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
    let use_case = ListWorktreesUseCase::new(ListWorktreesUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        list: Arc::new(list),
    });
    let request = ListWorktreesUseCaseRequest { target: TARGET };
    use_case.execute(request).await.unwrap().worktrees
}

fn worktree() -> RepoWorktree {
    RepoWorktree {
        worktree: Worktree {
            path: "/wt/agent".into(),
            branch: Some("agent/fix".into()),
            main: false,
        },
        session_id: Some(AGENT),
    }
}

#[tokio::test]
async fn they_are_the_ones_of_the_repository() {
    let mut list = MockListRepoWorktreesService::default();
    list.expect_execute()
        .withf(|request| request.dir == "/code/app")
        .times(1)
        .returning(|_| {
            Ok(ListRepoWorktreesServiceResponse {
                worktrees: vec![worktree()],
            })
        });

    let worktrees = run(true, list).await;

    assert_eq!(worktrees, [worktree()]);
}

#[tokio::test]
async fn outside_a_repository_there_are_none() {
    let worktrees = run(false, MockListRepoWorktreesService::default()).await;

    assert_eq!(worktrees, []);
}
