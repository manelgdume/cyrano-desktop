use super::*;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{Branch, ProjectId, RepoStatus};
use cyrano_domain::ports::{MockCreateBranch, MockGetRepoStatus, MockListBranches, MockSwitchBranch};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

/// The project itself: an agent's worktree stays on its branch.
const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: None,
};

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    get_status: MockGetRepoStatus,
    list_branches: MockListBranches,
    switch: MockSwitchBranch,
    create: MockCreateBranch,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, a repository with `main`, `origin/main`, `origin/team/login`
    /// and `feature/x`.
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
            .list_branches
            .expect_execute()
            .with(eq("/code/app"))
            .returning(|_| {
                Ok(vec![
                    branch("main", false),
                    branch("origin/main", true),
                    branch("origin/team/login", true),
                    branch("feature/x", false),
                ])
            });
        mocks
    }

    fn expect_created(
        &mut self,
        branch: &'static str,
        track: Option<&'static str>,
        start: Option<&'static str>,
    ) {
        self.create
            .expect_execute()
            .withf(move |input| {
                (input.dir, input.branch) == ("/code/app", branch)
                    && (input.track, input.start) == (track, start)
            })
            .times(1)
            .returning(|_| Ok(()));
    }

    /// The change is announced, and the status read after it.
    fn expect_changed(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
        self.get_status
            .expect_execute()
            .with(eq("/code/app"))
            .times(1)
            .returning(|_| Ok(status()));
    }

    async fn run(self, request: SwitchBranchUseCaseRequest) -> Result<RepoStatus, DomainError> {
        let use_case = SwitchBranchUseCase::new(SwitchBranchUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            list_branches: Arc::new(self.list_branches),
            switch: Arc::new(self.switch),
            create: Arc::new(self.create),
        });
        Ok(use_case.execute(request).await?.status)
    }
}

fn branch(name: &str, remote: bool) -> Branch {
    Branch {
        name: name.into(),
        current: name == "main",
        remote,
    }
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("fix".into()),
        ..RepoStatus::default()
    }
}

fn switch_to(branch: &str) -> SwitchBranchUseCaseRequest {
    SwitchBranchUseCaseRequest {
        project_id: TARGET.project_id,
        branch: branch.into(),
        create: false,
        start: None,
    }
}

fn create(branch: &str, start: Option<&str>) -> SwitchBranchUseCaseRequest {
    SwitchBranchUseCaseRequest {
        create: true,
        start: start.map(String::from),
        ..switch_to(branch)
    }
}

#[tokio::test]
async fn a_branch_that_is_here_is_checked_out() {
    for (asked, local) in [
        ("main", "main"),
        ("origin/main", "main"),
        // The part before the slash is a remote only in a remote one.
        ("feature/x", "feature/x"),
    ] {
        let mut mocks = Mocks::in_repository();
        mocks
            .switch
            .expect_execute()
            .withf(move |input| (input.dir, input.branch) == ("/code/app", local))
            .times(1)
            .returning(|_| Ok(()));
        mocks.expect_changed();

        let result = mocks.run(switch_to(asked)).await;

        assert_eq!(result, Ok(status()), "{asked}");
    }
}

#[tokio::test]
async fn a_remote_branch_gets_a_local_one_the_first_time() {
    let mut mocks = Mocks::in_repository();
    mocks.expect_created("team/login", Some("origin/team/login"), None);
    mocks.expect_changed();

    let result = mocks.run(switch_to("origin/team/login")).await;

    assert_eq!(result, Ok(status()));
}

#[tokio::test]
async fn only_a_branch_that_exists_can_be_switched_to() {
    let error = Mocks::in_repository().run(switch_to("gone")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("there is no branch \"gone\""), "{error}");
}

#[tokio::test]
async fn a_new_branch_starts_where_it_is_told() {
    for (name, start, created, from) in [
        (" fix/login ", None, "fix/login", None),
        ("fix", Some(" v1.0 "), "fix", Some("v1.0")),
    ] {
        let mut mocks = Mocks::in_repository();
        mocks.expect_created(created, None, from);
        mocks.expect_changed();

        let result = mocks.run(create(name, start)).await;

        assert_eq!(result, Ok(status()), "{name}");
    }
}

#[tokio::test]
async fn new_branches_need_names_git_takes() {
    for (name, start, refused) in [
        ("fix", Some("--orphan"), "--orphan"),
        ("has space", None, "has space"),
        ("--orphan", None, "--orphan"),
    ] {
        let error = Mocks::in_repository().run(create(name, start)).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{name} from {start:?}");
        let reason = format!("\"{refused}\" is not a valid name");
        assert!(error.message.contains(&reason), "{error}");
    }
}

#[tokio::test]
async fn a_checkout_git_refuses_is_not_announced() {
    let mut mocks = Mocks::in_repository();
    mocks
        .switch
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("your changes would be overwritten")));

    let error = mocks.run(switch_to("main")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
