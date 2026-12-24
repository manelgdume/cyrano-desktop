use super::*;
use crate::response::UpdateSessionServiceResponse;
use crate::services::MockUpdateSessionService;
use cyrano_domain::entities::{ProjectId, SessionId, Settings};
use cyrano_domain::exceptions::{StorageError, WorkspaceError, WorkspaceResult};
use cyrano_domain::ports::{MockCreateWorktree, MockFileExists, MockHasCommits, MockIsRepository};
use cyrano_domain::repositories::MockSettingsRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
/// The base folder, the project's name and the end of the session's id.
const WORKTREE: &str = "/wt/my-api-00000002";
const FORK_POINT: &str = "refs/cyrano/checkpoints/x^";

#[derive(Default)]
struct Mocks {
    is_repository: MockIsRepository,
    has_commits: MockHasCommits,
    create_worktree: MockCreateWorktree,
    file_exists: MockFileExists,
    settings: MockSettingsRepository,
    update_session: MockUpdateSessionService,
}

impl Mocks {
    /// Whether agents get a worktree each.
    fn with_worktrees(worktree_per_agent: bool) -> Self {
        let mut mocks = Self::default();
        mocks.settings.expect_get().returning(move || {
            Ok(Settings {
                worktree_per_agent,
                ..Settings::default()
            })
        });
        mocks
    }

    /// With worktrees on and a project that has something to branch from.
    fn with_repository() -> Self {
        let mut mocks = Self::with_worktrees(true);
        mocks
            .is_repository
            .expect_execute()
            .with(eq("/code/api"))
            .times(1)
            .returning(|_| Ok(true));
        mocks
            .has_commits
            .expect_execute()
            .with(eq("/code/api"))
            .times(1)
            .returning(|_| Ok(true));
        mocks
    }

    /// The session has a worktree, whose folder may be gone.
    fn expect_folder(&mut self, found: WorkspaceResult<bool>) {
        self.file_exists
            .expect_execute()
            .withf(|folder| (folder.root, folder.path) == (WORKTREE, WORKTREE))
            .times(1)
            .return_const(found);
    }

    /// Only its worktree changes in the session, which the user can be changing too.
    fn expect_moved(&mut self, moved: Result<(), DomainError>) {
        let changes = SessionChanges {
            worktree_path: Change::Set(WORKTREE.into()),
            ..SessionChanges::default()
        };
        self.update_session
            .expect_execute()
            .withf(move |request| request.session_id == agent().id && request.changes == changes)
            .times(1)
            .returning(move |_| {
                moved.clone()?;
                Ok(UpdateSessionServiceResponse {
                    session: agent_in_worktree(),
                })
            });
    }

    /// Prepares `session`, a fork when it says where it starts.
    async fn prepare(self, session: Session, start: Option<&str>) -> Result<Session, DomainError> {
        let service = PrepareWorktreeService::new(PrepareWorktreeServiceDeps {
            is_repository: Arc::new(self.is_repository),
            has_commits: Arc::new(self.has_commits),
            create_worktree: Arc::new(self.create_worktree),
            file_exists: Arc::new(self.file_exists),
            settings: Arc::new(self.settings),
            update_session: Arc::new(self.update_session),
            base_dir: "/wt".into(),
        });
        let project = Project::new(PROJECT, "My API", "/code/api", OffsetDateTime::UNIX_EPOCH).unwrap();
        let response = service
            .execute(PrepareWorktreeServiceRequest {
                session,
                project: &project,
                start,
            })
            .await?;
        Ok(response.session)
    }
}

/// An agent with a branch and no worktree yet.
fn agent() -> Session {
    let id = SessionId(Uuid::from_u128(2));
    Session {
        branch: Some("agent/fix-login".into()),
        ..Session::new(id, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn agent_in_worktree() -> Session {
    Session {
        worktree_path: Some(WORKTREE.into()),
        ..agent()
    }
}

#[tokio::test]
async fn the_agent_moves_to_a_worktree_on_its_branch() {
    let mut mocks = Mocks::with_repository();
    mocks
        .create_worktree
        .expect_execute()
        .withf(|input| {
            (input.repo, input.path) == ("/code/api", WORKTREE)
                && (input.branch, input.start) == ("agent/fix-login", None)
        })
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_moved(Ok(()));

    let prepared = mocks.prepare(agent(), None).await;

    assert_eq!(prepared, Ok(agent_in_worktree()));
}

#[tokio::test]
async fn the_worktree_starts_from_the_base_branch_unless_a_fork_says_where() {
    for (fork_point, expected) in [(None, "develop"), (Some(FORK_POINT), FORK_POINT)] {
        let mut mocks = Mocks::with_repository();
        mocks
            .create_worktree
            .expect_execute()
            .withf(move |input| input.start == Some(expected))
            .times(1)
            .returning(|_| Ok(()));
        mocks.expect_moved(Ok(()));
        let session = Session {
            base_branch: Some("develop".into()),
            ..agent()
        };

        let prepared = mocks.prepare(session, fork_point).await.unwrap();

        assert_eq!(prepared.worktree_path.as_deref(), Some(WORKTREE), "{expected}");
    }
}

#[tokio::test]
async fn an_agent_that_already_has_a_worktree_stays_in_it() {
    for found in [Ok(true), Err(WorkspaceError::io("access denied"))] {
        let mut mocks = Mocks::default();
        mocks.expect_folder(found.clone());

        let prepared = mocks.prepare(agent_in_worktree(), None).await;

        assert_eq!(prepared, Ok(agent_in_worktree()), "{found:?}");
    }
}

/// Whatever the settings say now: its work is on that branch.
#[tokio::test]
async fn a_worktree_whose_folder_was_deleted_is_made_again_where_it_was() {
    let mut mocks = Mocks::default();
    mocks.expect_folder(Ok(false));
    mocks
        .create_worktree
        .expect_execute()
        .withf(|input| {
            (input.repo, input.path) == ("/code/api", WORKTREE) && input.branch == "agent/fix-login"
        })
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_moved(Ok(()));

    let prepared = mocks.prepare(agent_in_worktree(), None).await;

    assert_eq!(prepared, Ok(agent_in_worktree()));
}

#[tokio::test]
async fn without_a_branch_or_with_worktrees_off_the_agent_works_in_the_project() {
    let without_branch = Session {
        branch: None,
        ..agent()
    };
    for (case, worktrees, session) in [("no branch", true, without_branch), ("off", false, agent())] {
        let prepared = Mocks::with_worktrees(worktrees)
            .prepare(session.clone(), None)
            .await;

        assert_eq!(prepared, Ok(session), "{case}");
    }
}

#[tokio::test]
async fn a_project_with_nothing_to_branch_from_is_worked_in_directly() {
    for (case, is_repository, has_commits) in [
        ("not a repository", Ok(false), Ok(true)),
        (
            "git can't tell if it is one",
            Err(GitError::command_failed("no git")),
            Ok(true),
        ),
        ("no commits", Ok(true), Ok(false)),
        (
            "git can't tell if it has commits",
            Ok(true),
            Err(GitError::command_failed("no git")),
        ),
    ] {
        let mut mocks = Mocks::with_worktrees(true);
        mocks.is_repository.expect_execute().return_const(is_repository);
        mocks.has_commits.expect_execute().return_const(has_commits);

        let prepared = mocks.prepare(agent(), None).await;

        assert_eq!(prepared, Ok(agent()), "{case}");
    }
}

/// The agent must not edit the project folder instead.
#[tokio::test]
async fn a_worktree_that_can_not_be_made_stops_the_run() {
    let mut mocks = Mocks::with_repository();
    mocks
        .create_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("invalid reference: gone")));

    let error = mocks.prepare(agent(), None).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("invalid reference: gone"), "{error}");
    assert!(error.message.contains("One worktree per agent"), "{error}");
}

#[tokio::test]
async fn a_move_that_is_not_saved_stops_the_run() {
    let mut mocks = Mocks::with_repository();
    mocks
        .create_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Ok(()));
    mocks.expect_moved(Err(StorageError::unavailable("disk full").into()));

    let error = mocks.prepare(agent(), None).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
