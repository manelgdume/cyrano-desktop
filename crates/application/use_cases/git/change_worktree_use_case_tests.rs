use super::*;
use crate::request::GitTarget;
use crate::response::{ListRepoWorktreesServiceResponse, RepoWorktree, ResolveRepoDirServiceResponse};
use crate::services::{MockAnnounceChangesService, MockListRepoWorktreesService, MockResolveRepoDirService};
use cyrano_domain::entities::{FileChange, ProjectId, RepoStatus, SessionId, Worktree};
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{MockCreateWorktree, MockDeleteWorktree, MockGetRepoStatus};
use cyrano_domain::value_objects::ChangeKind;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const TARGET: GitTarget = GitTarget {
    project_id: ProjectId(Uuid::from_u128(1)),
    session_id: None,
};
const AGENT: SessionId = SessionId(Uuid::from_u128(2));

#[derive(Default)]
struct Mocks {
    dir: MockResolveRepoDirService,
    announce: MockAnnounceChangesService,
    list: MockListRepoWorktreesService,
    get_status: MockGetRepoStatus,
    create: MockCreateWorktree,
    delete: MockDeleteWorktree,
}

impl Mocks {
    /// `TARGET` is in `/code/app`, whose worktrees are read `reads` times.
    fn in_repository(reads: usize) -> Self {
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
            .list
            .expect_execute()
            .withf(|request| request.dir == "/code/app")
            .times(reads)
            .returning(|_| {
                Ok(ListRepoWorktreesServiceResponse {
                    worktrees: worktrees(),
                })
            });
        mocks
    }

    fn expect_deleted(&mut self, force: bool, deleted: GitResult<()>) {
        self.delete
            .expect_execute()
            .withf(move |input| (input.repo, input.path, input.force) == ("/code/app", "/wt/mine", force))
            .times(1)
            .return_const(deleted);
    }

    fn expect_announced(&mut self) {
        self.announce
            .expect_execute()
            .withf(|request| request.target == TARGET)
            .times(1)
            .return_const(());
    }

    /// The worktrees left, and whether the one to delete was kept.
    async fn run(self, action: WorktreeAction) -> Result<(Vec<RepoWorktree>, bool), DomainError> {
        let use_case = ChangeWorktreeUseCase::new(ChangeWorktreeUseCaseDeps {
            dir: Arc::new(self.dir),
            announce: Arc::new(self.announce),
            list: Arc::new(self.list),
            get_status: Arc::new(self.get_status),
            create: Arc::new(self.create),
            delete: Arc::new(self.delete),
        });
        let target = TARGET;
        let response = use_case
            .execute(ChangeWorktreeUseCaseRequest { target, action })
            .await?;
        Ok((response.worktrees, response.kept))
    }
}

fn worktree(path: &str, main: bool, session_id: Option<SessionId>) -> RepoWorktree {
    RepoWorktree {
        worktree: Worktree {
            path: path.into(),
            branch: None,
            main,
        },
        session_id,
    }
}

/// The repository's own folder, the project (a worktree of it), an agent's and the user's.
fn worktrees() -> Vec<RepoWorktree> {
    vec![
        worktree("/code/main", true, None),
        worktree("/code/app", false, None),
        worktree("/wt/agent", false, Some(AGENT)),
        worktree("/wt/mine", false, None),
    ]
}

fn dirty() -> RepoStatus {
    RepoStatus {
        changes: vec![FileChange {
            path: "a.rs".into(),
            kind: ChangeKind::Modified,
            staged: false,
            added: 1,
            removed: 0,
        }],
        ..RepoStatus::default()
    }
}

fn create(path: &str, branch: &str) -> WorktreeAction {
    WorktreeAction::Create {
        path: path.into(),
        branch: branch.into(),
    }
}

fn delete(path: &str, force: bool) -> WorktreeAction {
    WorktreeAction::Delete {
        path: path.into(),
        force,
    }
}

#[tokio::test]
async fn a_new_one_is_made_and_the_list_says_which_agent_works_where() {
    let mut mocks = Mocks::in_repository(1);
    mocks
        .create
        .expect_execute()
        .withf(|input| {
            (input.repo, input.path) == ("/code/app", "/wt/x") && (input.branch, input.start) == ("fix", None)
        })
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_announced();

    let result = mocks.run(create(" /wt/x ", " fix ")).await;

    assert_eq!(result, Ok((worktrees(), false)));
}

#[tokio::test]
async fn a_new_one_needs_a_folder_and_a_branch() {
    for (path, branch, reason) in [
        ("  ", "fix", "it needs a folder"),
        ("--detach", "fix", "it needs a folder"),
        ("/wt/x", "has space", "\"has space\" is not a valid branch name"),
    ] {
        let error = Mocks::in_repository(0)
            .run(create(path, branch))
            .await
            .expect_err(reason);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{reason}");
        assert!(error.message.contains(reason), "{error}");
    }
}

#[tokio::test]
async fn one_without_changes_is_deleted() {
    let mut mocks = Mocks::in_repository(2);
    mocks
        .get_status
        .expect_execute()
        .with(eq("/wt/mine"))
        .times(1)
        .returning(|_| Ok(RepoStatus::default()));
    mocks.expect_deleted(false, Ok(()));
    mocks.expect_announced();

    let result = mocks.run(delete("/wt/mine/", false)).await;

    assert_eq!(result, Ok((worktrees(), false)));
}

#[tokio::test]
async fn one_that_has_changes_or_may_have_them_is_kept_until_forced() {
    for (case, status) in [
        ("changes", Ok(dirty())),
        ("git can't tell", Err(GitError::command_failed("it stopped"))),
    ] {
        for force in [false, true] {
            let mut mocks = Mocks::in_repository(2);
            mocks.get_status.expect_execute().return_const(status.clone());
            if force {
                mocks.expect_deleted(true, Ok(()));
            }
            mocks.expect_announced();

            let (_, kept) = mocks.run(delete("/wt/mine", force)).await.unwrap();

            assert_eq!(kept, !force, "{case}, force: {force}");
        }
    }
}

#[tokio::test]
async fn the_project_and_an_agents_worktree_cannot_be_deleted() {
    for (path, reason) in [
        ("/code/main", "this folder is the project itself"),
        ("/code/app", "this folder is the project itself"),
        ("/wt/agent/", "an agent works in it"),
        ("/etc", "there is none at /etc"),
    ] {
        let error = Mocks::in_repository(1)
            .run(delete(path, true))
            .await
            .expect_err(path);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{path}");
        assert!(error.message.contains(reason), "{path}: {error}");
    }
}

#[tokio::test]
async fn one_git_does_not_delete_is_an_error_and_is_not_announced() {
    let mut mocks = Mocks::in_repository(1);
    mocks
        .get_status
        .expect_execute()
        .returning(|_| Ok(RepoStatus::default()));
    mocks.expect_deleted(true, Err(GitError::command_failed("the folder is in use")));

    let error = mocks.run(delete("/wt/mine", true)).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
