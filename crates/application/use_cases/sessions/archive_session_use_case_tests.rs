use super::*;
use crate::response::{StopAgentsServiceResponse, UpdateSessionServiceResponse};
use crate::services::{MockRemoveWorktreeService, MockStopAgentsService, MockUpdateSessionService};
use cyrano_domain::entities::{Project, ProjectId, Session, SessionId};
use cyrano_domain::exceptions::{GitError, StorageError, StorageResult};
use cyrano_domain::repositories::MockProjectRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const AGENT: SessionId = SessionId(Uuid::from_u128(2));

#[derive(Default)]
struct Mocks {
    stop_agents: MockStopAgentsService,
    update_session: MockUpdateSessionService,
    projects: MockProjectRepository,
    remove_worktree: MockRemoveWorktreeService,
    order: Sequence,
}

impl Mocks {
    /// The agent of `AGENT` is stopped first.
    fn with_agent() -> Self {
        let mut mocks = Self::default();
        mocks
            .stop_agents
            .expect_execute()
            .withf(|request| request.session_ids == [AGENT])
            .times(1)
            .in_sequence(&mut mocks.order)
            .returning(|_| Ok(StopAgentsServiceResponse { stopped: 1 }));
        mocks
    }

    fn expect_project(&mut self, found: StorageResult<Option<Project>>) {
        self.projects
            .expect_get()
            .with(eq(PROJECT))
            .times(1)
            .return_const(found);
    }

    /// Then its worktree goes, if there is no uncommitted work in it.
    fn expect_worktree_removed(&mut self, removed: Result<(), DomainError>) {
        self.remove_worktree
            .expect_execute()
            .withf(|request| {
                *request.session == archived_agent() && *request.project == project() && !request.force
            })
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(removed);
    }

    /// Then this changes in it, or not. It is archived already when it can be read.
    fn expect_update(&mut self, changes: SessionChanges, updated: Result<(), DomainError>) {
        self.update_session
            .expect_execute()
            .withf(move |request| request.session_id == AGENT && request.changes == changes)
            .times(1)
            .in_sequence(&mut self.order)
            .returning(move |_| {
                updated.clone()?;
                Ok(UpdateSessionServiceResponse {
                    session: archived_agent(),
                })
            });
    }

    fn expect_archived(&mut self, archived: Result<(), DomainError>) {
        let changes = SessionChanges {
            archived: Some(true),
            ..SessionChanges::default()
        };
        self.expect_update(changes, archived);
    }

    fn expect_worktree_noted_as_gone(&mut self, noted: Result<(), DomainError>) {
        let changes = SessionChanges {
            worktree_path: Change::Reset,
            ..SessionChanges::default()
        };
        self.expect_update(changes, noted);
    }

    async fn run(self) -> Result<(), DomainError> {
        let use_case = ArchiveSessionUseCase::new(ArchiveSessionUseCaseDeps {
            stop_agents: Arc::new(self.stop_agents),
            update_session: Arc::new(self.update_session),
            projects: Arc::new(self.projects),
            remove_worktree: Arc::new(self.remove_worktree),
        });
        use_case.execute(ArchiveSessionUseCaseRequest { id: AGENT }).await
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// In a worktree of its own.
fn archived_agent() -> Session {
    Session {
        worktree_path: Some("/wt/a".into()),
        archived: true,
        ..Session::new(AGENT, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn disk_full() -> DomainError {
    StorageError::unavailable("disk full").into()
}

/// It is archived even if the app can't note that the worktree is gone.
#[tokio::test]
async fn an_agent_stops_and_is_archived_and_then_its_worktree_goes() {
    for noted in [Ok(()), Err(disk_full())] {
        let mut mocks = Mocks::with_agent();
        mocks.expect_project(Ok(Some(project())));
        mocks.expect_archived(Ok(()));
        mocks.expect_worktree_removed(Ok(()));
        mocks.expect_worktree_noted_as_gone(noted.clone());

        let result = mocks.run().await;

        assert_eq!(result, Ok(()), "{noted:?}");
    }
}

#[tokio::test]
async fn an_agent_that_can_not_be_archived_keeps_its_worktree() {
    let mut mocks = Mocks::with_agent();
    mocks.expect_archived(Err(disk_full()));

    let error = mocks.run().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// Git refuses to remove one with uncommitted work.
#[tokio::test]
async fn a_worktree_that_can_not_be_removed_stays_with_the_archived_agent() {
    let mut mocks = Mocks::with_agent();
    mocks.expect_project(Ok(Some(project())));
    mocks.expect_archived(Ok(()));
    mocks.expect_worktree_removed(Err(GitError::command_failed("it has changes").into()));

    let result = mocks.run().await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn an_agent_is_archived_even_if_its_project_is_not_found() {
    for found in [Ok(None), Err(StorageError::unavailable("disk full"))] {
        let mut mocks = Mocks::with_agent();
        mocks.expect_project(found.clone());
        mocks.expect_archived(Ok(()));

        let result = mocks.run().await;

        assert_eq!(result, Ok(()), "{found:?}");
    }
}

#[tokio::test]
async fn a_session_that_does_not_exist_is_not_found() {
    let mut mocks = Mocks::with_agent();
    mocks.expect_archived(Err(DomainError::new(ErrorKind::NotFound, "session not found")));

    let error = mocks.run().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
