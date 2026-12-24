use super::*;
use crate::request::GitTarget;
use crate::response::ResolveGitDirServiceResponse;
use crate::services::MockResolveGitDirService;
use cyrano_domain::entities::{ProjectId, PullRequest, SessionId};
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{MockGetPullRequest, MockIsRepository};
use cyrano_domain::value_objects::PullRequestState;
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

/// The pull request of `TARGET`, in `/code/app`, which may not be a repository.
async fn run(is_repository: bool, get_pull_request: MockGetPullRequest) -> Option<PullRequest> {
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
    let use_case = GetPullRequestUseCase::new(GetPullRequestUseCaseDeps {
        dir: Arc::new(dir),
        is_repository: Arc::new(repository),
        get_pull_request: Arc::new(get_pull_request),
    });
    let request = GetPullRequestUseCaseRequest { target: TARGET };
    use_case.execute(request).await.unwrap().pull_request
}

/// A code host that answers this.
fn code_host(answer: GitResult<Option<PullRequest>>) -> MockGetPullRequest {
    let mut get_pull_request = MockGetPullRequest::default();
    get_pull_request
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .return_const(answer);
    get_pull_request
}

fn pull_request() -> PullRequest {
    PullRequest {
        number: 12,
        url: "https://host/app/pull/12".into(),
        title: "Fix login".into(),
        state: PullRequestState::Open,
    }
}

#[tokio::test]
async fn it_is_the_one_of_the_branch() {
    let found = run(true, code_host(Ok(Some(pull_request())))).await;

    assert_eq!(found, Some(pull_request()));
}

/// Without a remote or `gh` there is no badge, and no error on every refresh.
#[tokio::test]
async fn a_code_host_that_does_not_answer_means_no_pull_request() {
    let answer = Err(GitError::command_failed("gh: command not found"));

    let found = run(true, code_host(answer)).await;

    assert_eq!(found, None);
}

#[tokio::test]
async fn outside_a_repository_there_is_no_pull_request() {
    let found = run(false, MockGetPullRequest::default()).await;

    assert_eq!(found, None);
}
