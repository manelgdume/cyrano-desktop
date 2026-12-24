use super::*;
use crate::request::GitTarget;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{
    MockFetchRemote, MockForcePushBranch, MockGetRepoStatus, MockPullBranch, MockPullFrom, MockPushBranch,
    MockPushToRemote,
};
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
    get_status: MockGetRepoStatus,
    fetch: MockFetchRemote,
    pull: MockPullBranch,
    pull_from: MockPullFrom,
    push: MockPushBranch,
    push_to: MockPushToRemote,
    force_push: MockForcePushBranch,
    order: Sequence,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, on a branch that may follow a remote one.
    fn on_branch(upstream: Option<&str>) -> Self {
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
            .get_status
            .expect_execute()
            .with(eq("/code/app"))
            .return_const(Ok(status(upstream)));
        mocks
    }

    fn expect_fetch(&mut self, scope: FetchScope) {
        self.fetch
            .expect_execute()
            .withf(move |input| input.dir == "/code/app" && *input.scope == scope)
            .times(1)
            .returning(|_| Ok(()));
    }

    fn expect_pull(&mut self, rebase: bool, pulled: GitResult<()>) {
        self.pull
            .expect_execute()
            .withf(move |input| (input.dir, input.rebase) == ("/code/app", rebase))
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(pulled);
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
            .return_const(());
    }

    async fn run(self, action: SyncAction) -> Result<RepoStatus, DomainError> {
        let use_case = SyncBranchUseCase::new(SyncBranchUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            fetch: Arc::new(self.fetch),
            pull: Arc::new(self.pull),
            pull_from: Arc::new(self.pull_from),
            push: Arc::new(self.push),
            push_to: Arc::new(self.push_to),
            force_push: Arc::new(self.force_push),
        });
        let target = TARGET;
        let response = use_case
            .execute(SyncBranchUseCaseRequest { target, action })
            .await?;
        Ok(response.status)
    }
}

fn status(upstream: Option<&str>) -> RepoStatus {
    RepoStatus {
        upstream: upstream.map(String::from),
        ..RepoStatus::default()
    }
}

fn pull_from(branch: &str) -> SyncAction {
    SyncAction::PullFrom {
        branch: branch.into(),
    }
}

fn push_to(remote: &str) -> SyncAction {
    SyncAction::PushTo {
        remote: remote.into(),
    }
}

#[tokio::test]
async fn it_fetches_as_much_as_it_is_asked() {
    for (action, scope) in [
        (SyncAction::Fetch, FetchScope::Upstream),
        (SyncAction::FetchPrune, FetchScope::Pruned),
        (SyncAction::FetchAll, FetchScope::All),
    ] {
        let mut mocks = Mocks::on_branch(None);
        mocks.expect_fetch(scope);
        mocks.expect_announced();

        let result = mocks.run(action.clone()).await;

        assert_eq!(result, Ok(status(None)), "{action:?}");
    }
}

#[tokio::test]
async fn it_pulls_rebasing_only_when_asked() {
    for (action, rebase) in [(SyncAction::Pull, false), (SyncAction::PullRebase, true)] {
        let mut mocks = Mocks::on_branch(Some("origin/x"));
        mocks.expect_pull(rebase, Ok(()));
        mocks.expect_announced();

        let result = mocks.run(action.clone()).await;

        assert_eq!(result, Ok(status(Some("origin/x"))), "{action:?}");
    }
}

#[tokio::test]
async fn it_pulls_from_any_branch() {
    let mut mocks = Mocks::on_branch(None);
    mocks
        .pull_from
        .expect_execute()
        .withf(|input| (input.dir, input.branch) == ("/code/app", "origin/x"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_announced();

    let result = mocks.run(pull_from(" origin/x ")).await;

    assert_eq!(result, Ok(status(None)));
}

#[tokio::test]
async fn it_pushes_without_force() {
    let mut mocks = Mocks::on_branch(None);
    mocks.expect_push(Ok(()));
    mocks.expect_announced();

    let result = mocks.run(SyncAction::Push).await;

    assert_eq!(result, Ok(status(None)));
}

#[tokio::test]
async fn it_pushes_to_any_remote() {
    let mut mocks = Mocks::on_branch(None);
    mocks
        .push_to
        .expect_execute()
        .withf(|input| (input.dir, input.remote) == ("/code/app", "fork"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_announced();

    let result = mocks.run(push_to(" fork ")).await;

    assert_eq!(result, Ok(status(None)));
}

#[tokio::test]
async fn it_pushes_by_force_when_asked() {
    let mut mocks = Mocks::on_branch(None);
    mocks
        .force_push
        .expect_execute()
        .with(eq("/code/app"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_announced();

    let result = mocks.run(SyncAction::ForcePush).await;

    assert_eq!(result, Ok(status(None)));
}

#[tokio::test]
async fn sync_pulls_before_pushing_if_there_is_something_to_pull_from() {
    for upstream in [Some("origin/x"), None] {
        let mut mocks = Mocks::on_branch(upstream);
        if upstream.is_some() {
            mocks.expect_pull(true, Ok(()));
        }
        mocks.expect_push(Ok(()));
        mocks.expect_announced();

        let result = mocks.run(SyncAction::Sync).await;

        assert_eq!(result, Ok(status(upstream)));
    }
}

#[tokio::test]
async fn a_branch_without_a_remote_one_cannot_be_pulled() {
    for action in [SyncAction::Pull, SyncAction::PullRebase] {
        let mut mocks = Mocks::on_branch(None);
        mocks.announce.expect_execute().return_const(());

        let error = mocks.run(action.clone()).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{action:?}");
        assert!(error.message.contains("push it first"), "{action:?}: {error}");
    }
}

#[tokio::test]
async fn a_name_git_could_read_as_an_option_is_refused() {
    for (action, reason) in [
        (pull_from("--all"), "branch: \"--all\" is not a valid name"),
        (push_to("--exec=x"), "remote: \"--exec=x\" is not a valid name"),
    ] {
        let mut mocks = Mocks::on_branch(Some("origin/x"));
        mocks.announce.expect_execute().return_const(());

        let error = mocks.run(action).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{reason}");
        assert!(error.message.contains(reason), "{error}");
    }
}

/// It has changed files, and nothing may be pushed then.
#[tokio::test]
async fn a_sync_whose_pull_stops_at_a_conflict_pushes_nothing_and_is_announced() {
    let mut mocks = Mocks::on_branch(Some("origin/x"));
    mocks.expect_pull(true, Err(GitError::command_failed("conflict in a.rs")));
    mocks.expect_announced();

    let error = mocks.run(SyncAction::Sync).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_sync_that_can_not_push_is_announced_for_what_it_pulled() {
    let mut mocks = Mocks::on_branch(Some("origin/x"));
    mocks.expect_pull(true, Ok(()));
    mocks.expect_push(Err(GitError::command_failed("rejected")));
    mocks.expect_announced();

    let error = mocks.run(SyncAction::Sync).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
