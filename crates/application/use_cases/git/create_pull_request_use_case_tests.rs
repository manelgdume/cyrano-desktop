use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, PullRequest, SessionId};
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{MockCreatePullRequest, MockGetDefaultBranch, MockPushBranch};
use cyrano_domain::value_objects::PullRequestState;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: Some(SessionId(Uuid::from_u128(2))),
};

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    get_default_branch: MockGetDefaultBranch,
    push: MockPushBranch,
    create_pull_request: MockCreatePullRequest,
    order: Sequence,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, a repository whose default branch is `develop`.
    fn in_repository() -> Self {
        let mut mocks = Self::default();
        mocks
            .dir
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .returning(|_| {
                Ok(ResolveRepoDirServiceResponse {
                    dir: "/code/app".into(),
                })
            });
        mocks
            .get_default_branch
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .returning(|_| Ok("develop".into()));
        mocks
    }

    fn expect_push(&mut self, pushed: GitResult<()>) {
        self.push
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(pushed);
    }

    fn expect_announced(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(());
    }

    fn expect_open(&mut self, opened: GitResult<PullRequest>) {
        self.create_pull_request
            .expect_execute()
            .withf(|input| {
                (input.dir, input.base) == ("/code/app", "develop")
                    && (input.title, input.body) == ("Fix login", "It was broken.")
            })
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(opened);
    }

    async fn run(self, title: &str) -> Result<PullRequest, DomainError> {
        let use_case = CreatePullRequestUseCase::new(CreatePullRequestUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_default_branch: Arc::new(self.get_default_branch),
            push: Arc::new(self.push),
            create_pull_request: Arc::new(self.create_pull_request),
        });
        let request = CreatePullRequestUseCaseRequest {
            target: TARGET,
            title: title.into(),
            body: "It was broken.".into(),
        };
        Ok(use_case.execute(request).await?.pull_request)
    }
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
async fn the_branch_is_pushed_and_then_proposed_for_the_default_one() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_push(Ok(()));
    mocks.expect_open(Ok(pull_request()));
    mocks.expect_announced();

    let result = mocks.run(" Fix login ").await;

    assert_eq!(result, Ok(pull_request()));
}

#[tokio::test]
async fn without_a_title_nothing_is_pushed() {
    let error = Mocks::default().run("  ").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("pull_request.title"), "{error}");
}

#[tokio::test]
async fn a_branch_that_can_not_be_pushed_is_not_proposed() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_push(Err(GitError::command_failed("no remote")));

    let error = mocks.run("Fix login").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_pull_request_that_can_not_be_opened_is_an_error_and_the_push_is_announced() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_push(Ok(()));
    mocks.expect_open(Err(GitError::command_failed("gh: command not found")));
    mocks.expect_announced();

    let error = mocks.run("Fix login").await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("gh: command not found"), "{error}");
}
