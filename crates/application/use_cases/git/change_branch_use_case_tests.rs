use super::*;
use crate::response::ResolveRepoDirServiceResponse;
use crate::services::{MockAnnounceChangesService, MockResolveRepoDirService};
use cyrano_domain::entities::{ProjectId, RepoStatus, SessionId};
use cyrano_domain::ports::{
    MockDeleteBranch, MockDeleteRemoteBranch, MockGetRepoStatus, MockMergeBranch, MockRebaseBranch,
    MockRenameBranch,
};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const PROJECT: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: None,
};
const AGENT: GitTarget = GitTarget {
    session_id: Some(SessionId(Uuid::from_u128(2))),
    ..PROJECT
};

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    get_status: MockGetRepoStatus,
    merge: MockMergeBranch,
    rebase: MockRebaseBranch,
    rename: MockRenameBranch,
    delete: MockDeleteBranch,
    delete_remote: MockDeleteRemoteBranch,
}

impl Mocks {
    /// The project is in `/code/app`, and its agent in this folder.
    fn with_agent_in(agent_dir: &'static str) -> Self {
        let mut mocks = Self::default();
        mocks
            .dir
            .expect_execute()
            .withf(|request| request.target == PROJECT)
            .returning(|_| {
                Ok(ResolveRepoDirServiceResponse {
                    dir: "/code/app".into(),
                })
            });
        mocks
            .dir
            .expect_execute()
            .withf(|request| request.target == AGENT)
            .returning(|_| {
                Ok(ResolveRepoDirServiceResponse {
                    dir: agent_dir.into(),
                })
            });
        mocks
    }

    /// The change is announced, and the status read after it.
    fn expect_changed(&mut self, target: GitTarget, dir: &'static str) {
        self.expect_announced(target);
        self.get_status
            .expect_execute()
            .with(eq(dir))
            .times(1)
            .returning(|_| Ok(status()));
    }

    fn expect_announced(&mut self, target: GitTarget) {
        self.announce
            .expect_execute()
            .withf(move |request| request.target == target)
            .times(1)
            .return_const(());
    }

    fn expect_rename(&mut self, in_dir: &'static str, to: &'static str) {
        self.rename
            .expect_execute()
            .withf(move |input| (input.dir, input.name) == (in_dir, to))
            .times(1)
            .returning(|_| Ok(()));
    }

    /// The status after the change, and whether the branch was kept.
    async fn run(self, target: GitTarget, action: BranchAction) -> Result<(RepoStatus, bool), DomainError> {
        let use_case = ChangeBranchUseCase::new(ChangeBranchUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            get_status: Arc::new(self.get_status),
            merge: Arc::new(self.merge),
            rebase: Arc::new(self.rebase),
            rename: Arc::new(self.rename),
            delete: Arc::new(self.delete),
            delete_remote: Arc::new(self.delete_remote),
        });
        let response = use_case
            .execute(ChangeBranchUseCaseRequest { target, action })
            .await?;
        Ok((response.status, response.kept))
    }
}

fn status() -> RepoStatus {
    RepoStatus {
        branch: Some("agent/fix".into()),
        ..RepoStatus::default()
    }
}

fn merge(branch: &str) -> BranchAction {
    BranchAction::Merge {
        branch: branch.into(),
    }
}

fn rebase(onto: &str) -> BranchAction {
    BranchAction::Rebase { onto: onto.into() }
}

fn rename(name: &str) -> BranchAction {
    BranchAction::Rename { name: name.into() }
}

fn delete(branch: &str, force: bool) -> BranchAction {
    BranchAction::Delete {
        branch: branch.into(),
        force,
    }
}

fn delete_remote(branch: &str) -> BranchAction {
    BranchAction::DeleteRemote {
        branch: branch.into(),
    }
}

#[tokio::test]
async fn a_branch_can_be_merged_into_an_agents_own() {
    let mut mocks = Mocks::with_agent_in("/wt/agent");
    mocks
        .merge
        .expect_execute()
        .withf(|input| (input.dir, input.branch) == ("/wt/agent", "main"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed(AGENT, "/wt/agent");

    let result = mocks.run(AGENT, merge(" main ")).await;

    assert_eq!(result, Ok((status(), false)));
}

#[tokio::test]
async fn a_branch_can_be_put_on_top_of_another() {
    let mut mocks = Mocks::with_agent_in("/wt/agent");
    mocks
        .rebase
        .expect_execute()
        .withf(|input| (input.dir, input.onto) == ("/code/app", "main"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed(PROJECT, "/code/app");

    let result = mocks.run(PROJECT, rebase(" main ")).await;

    assert_eq!(result, Ok((status(), false)));
}

#[tokio::test]
async fn a_branch_can_be_deleted_from_its_remote() {
    let mut mocks = Mocks::with_agent_in("/wt/agent");
    mocks
        .delete_remote
        .expect_execute()
        .withf(|input| (input.dir, input.branch) == ("/code/app", "origin/x"))
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_changed(PROJECT, "/code/app");

    let result = mocks.run(PROJECT, delete_remote(" origin/x ")).await;

    assert_eq!(result, Ok((status(), false)));
}

#[tokio::test]
async fn a_branch_with_work_of_its_own_is_kept_until_forced() {
    for (force, deletion, kept) in [(false, Deletion::Kept, true), (true, Deletion::Done, false)] {
        let mut mocks = Mocks::with_agent_in("/wt/agent");
        mocks
            .delete
            .expect_execute()
            .withf(move |input| (input.dir, input.branch, input.force) == ("/code/app", "topic", force))
            .times(1)
            .returning(move |_| Ok(deletion));
        mocks.expect_changed(PROJECT, "/code/app");

        let result = mocks.run(PROJECT, delete(" topic ", force)).await;

        assert_eq!(result, Ok((status(), kept)), "force: {force}");
    }
}

#[tokio::test]
async fn a_branch_can_be_renamed_in_the_projects_folder() {
    // An agent without a worktree works there too.
    for target in [PROJECT, AGENT] {
        let mut mocks = Mocks::with_agent_in("/code/app");
        mocks.expect_rename("/code/app", "new");
        mocks.expect_changed(target, "/code/app");

        let result = mocks.run(target, rename(" new ")).await;

        assert_eq!(result, Ok((status(), false)), "{target:?}");
    }
}

/// Its session is tied to it.
#[tokio::test]
async fn the_branch_of_an_agents_worktree_keeps_its_name() {
    let mocks = Mocks::with_agent_in("/wt/agent");

    let error = mocks.run(AGENT, rename("new")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("an agent works on this branch"), "{error}");
}

#[tokio::test]
async fn a_name_git_could_read_as_an_option_never_reaches_it() {
    for action in [
        merge("--exec=x"),
        rebase("--exec=x"),
        rename("--exec=x"),
        delete("--exec=x", true),
        delete_remote("--exec=x"),
    ] {
        let mut mocks = Mocks::with_agent_in("/wt/agent");
        mocks.announce.expect_execute().return_const(());

        let error = mocks.run(PROJECT, action.clone()).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{action:?}");
        assert!(
            error.message.contains("\"--exec=x\" is not a valid name"),
            "{action:?}: {error}"
        );
    }
}

/// It has changed files.
#[tokio::test]
async fn a_merge_that_stops_at_a_conflict_is_announced_though_it_fails() {
    let mut mocks = Mocks::with_agent_in("/wt/agent");
    mocks
        .merge
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("conflict in a.rs")));
    mocks.expect_announced(AGENT);

    let error = mocks.run(AGENT, merge("main")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
