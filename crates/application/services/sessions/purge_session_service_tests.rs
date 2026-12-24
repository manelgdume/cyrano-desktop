use super::*;
use crate::services::MockRemoveWorktreeService;
use cyrano_domain::entities::{ProjectId, SessionId, Terminal, TerminalId};
use cyrano_domain::exceptions::{GitError, StorageError, TerminalError, TerminalResult};
use cyrano_domain::ports::{MockDeleteCheckpoints, MockDeleteMergedBranch, MockKillShell};
use cyrano_domain::repositories::{
    MockAttachmentRepository, MockProjectRepository, MockSessionRepository, MockTerminalRepository,
};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const AGENT: SessionId = SessionId(Uuid::from_u128(2));
const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(3));
const OTHER: SessionId = SessionId(Uuid::from_u128(4));

#[derive(Default)]
struct Mocks {
    sessions: MockSessionRepository,
    projects: MockProjectRepository,
    attachments: MockAttachmentRepository,
    remove_worktree: MockRemoveWorktreeService,
    terminals: MockTerminalRepository,
    kill_shell: MockKillShell,
    delete_checkpoints: MockDeleteCheckpoints,
    delete_branch: MockDeleteMergedBranch,
}

impl Mocks {
    /// With the project in `/code/app`, these sessions stored and no terminals.
    fn with_sessions(active: Vec<Session>, archived: Vec<Session>) -> Self {
        let mut mocks = Self::with_terminals(vec![]);
        mocks
            .projects
            .expect_get()
            .with(eq(PROJECT))
            .returning(|_| Ok(Some(project())));
        mocks
            .sessions
            .expect_list_active()
            .returning(move || Ok(active.clone()));
        mocks
            .sessions
            .expect_list_archived()
            .returning(move || Ok(archived.clone()));
        mocks
    }

    fn with_terminals(terminals: Vec<Terminal>) -> Self {
        let mut mocks = Self::default();
        mocks
            .terminals
            .expect_list_by_project()
            .with(eq(PROJECT))
            .return_const(Ok(terminals));
        mocks
    }

    /// The terminal goes with its shell, which had exited or not.
    fn expect_terminal_deleted(&mut self, killed: TerminalResult<()>) {
        self.kill_shell
            .expect_execute()
            .with(eq(TERMINAL))
            .times(1)
            .return_const(killed);
        self.terminals
            .expect_delete()
            .with(eq(TERMINAL))
            .times(1)
            .returning(|_| Ok(()));
    }

    /// The checkpoints and the worktree of the agent go.
    fn expect_folders_deleted(&mut self) {
        self.delete_checkpoints
            .expect_execute()
            .withf(|input| input.dir == "/code/app" && input.prefix == CheckpointName::session_prefix(AGENT))
            .times(1)
            .returning(|_| Ok(()));
        self.remove_worktree
            .expect_execute()
            .withf(|request| request.session.id == AGENT && *request.project == project() && request.force)
            .times(1)
            .returning(|_| Ok(()));
    }

    /// What is stored of the session goes, itself the last.
    fn expect_forgotten(&mut self, id: SessionId) {
        let mut order = Sequence::new();
        self.attachments
            .expect_delete_by_session()
            .with(eq(id))
            .times(1)
            .in_sequence(&mut order)
            .returning(|_| Ok(()));
        self.sessions
            .expect_delete()
            .with(eq(id))
            .times(1)
            .in_sequence(&mut order)
            .returning(|_| Ok(()));
    }

    async fn purge(self, session: &Session) -> Result<(), DomainError> {
        let service = PurgeSessionService::new(PurgeSessionServiceDeps {
            sessions: Arc::new(self.sessions),
            projects: Arc::new(self.projects),
            attachments: Arc::new(self.attachments),
            remove_worktree: Arc::new(self.remove_worktree),
            terminals: Arc::new(self.terminals),
            kill_shell: Arc::new(self.kill_shell),
            delete_checkpoints: Arc::new(self.delete_checkpoints),
            delete_branch: Arc::new(self.delete_branch),
        });
        service.execute(PurgeSessionServiceRequest { session }).await
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// It works in `/wt/a`, on a branch made for it.
fn agent() -> Session {
    Session {
        branch: Some("agent/fix".into()),
        worktree_path: Some("/wt/a".into()),
        ..Session::new(AGENT, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn terminal(id: TerminalId, cwd: &str) -> Terminal {
    Terminal {
        id,
        project_id: PROJECT,
        title: "Terminal 1".into(),
        branch: None,
        cwd: cwd.into(),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// Another agent, in a worktree of its own.
fn other_agent(branch: &str) -> Session {
    Session {
        id: OTHER,
        branch: Some(branch.into()),
        worktree_path: Some("/wt/b".into()),
        ..agent()
    }
}

#[tokio::test]
async fn an_agent_goes_with_the_terminals_in_its_worktree_and_the_others_stay() {
    for killed in [Ok(()), Err(TerminalError::failed("no such shell"))] {
        let in_the_project = terminal(TerminalId(Uuid::nil()), "/code/app");
        let mut mocks = Mocks::with_sessions(vec![agent()], vec![]);
        mocks.terminals = MockTerminalRepository::default();
        mocks
            .terminals
            .expect_list_by_project()
            .with(eq(PROJECT))
            .times(1)
            .return_const(Ok(vec![terminal(TERMINAL, "/wt/a"), in_the_project]));
        mocks.expect_folders_deleted();
        mocks.expect_terminal_deleted(killed.clone());
        mocks
            .delete_branch
            .expect_execute()
            .times(1)
            .returning(|_| Ok(()));
        mocks.expect_forgotten(AGENT);

        let result = mocks.purge(&agent()).await;

        assert_eq!(result, Ok(()), "{killed:?}");
    }
}

/// Git keeps a branch while a worktree has it checked out.
#[tokio::test]
async fn the_branch_goes_after_the_worktree_when_nobody_else_is_on_it() {
    let mut order = Sequence::new();
    let mut mocks = Mocks::with_sessions(vec![agent(), other_agent("agent/other")], vec![]);
    mocks
        .delete_checkpoints
        .expect_execute()
        .times(1)
        .returning(|_| Ok(()));
    mocks
        .remove_worktree
        .expect_execute()
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(()));
    mocks
        .delete_branch
        .expect_execute()
        .withf(|input| input.repo == "/code/app" && input.branch == "agent/fix")
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(()));
    mocks.expect_forgotten(AGENT);

    let result = mocks.purge(&agent()).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_branch_that_is_the_users_or_in_use_stays() {
    let of_the_user = Session {
        branch: Some("main".into()),
        ..agent()
    };
    let sharing = || vec![other_agent("agent/fix")];
    for (case, session, active, archived) in [
        ("the user's", of_the_user, vec![], vec![]),
        ("another session's too", agent(), sharing(), vec![]),
        ("an archived session's too", agent(), vec![], sharing()),
    ] {
        let mut mocks = Mocks::with_sessions(active, archived);
        mocks.expect_folders_deleted();
        mocks.expect_forgotten(AGENT);

        let result = mocks.purge(&session).await;

        assert_eq!(result, Ok(()), "{case}");
    }
}

#[tokio::test]
async fn what_is_only_tidying_up_does_not_keep_the_session() {
    let mut mocks = Mocks::with_sessions(vec![agent()], vec![]);
    mocks
        .delete_checkpoints
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("it stopped")));
    mocks
        .remove_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Ok(()));
    mocks
        .delete_branch
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("not fully merged")));
    mocks.expect_forgotten(AGENT);

    let result = mocks.purge(&agent()).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn without_its_project_only_the_terminals_and_the_session_go() {
    let mut mocks = Mocks::with_terminals(vec![terminal(TERMINAL, "/wt/a")]);
    mocks.projects.expect_get().times(1).returning(|_| Ok(None));
    mocks.expect_terminal_deleted(Ok(()));
    mocks.expect_forgotten(AGENT);

    let result = mocks.purge(&agent()).await;

    assert_eq!(result, Ok(()));
}

/// It can be deleted again and, until then, rewound.
#[tokio::test]
async fn an_agent_whose_worktree_can_not_be_removed_is_kept_with_its_terminals_and_checkpoints() {
    let mut mocks = Mocks::with_sessions(vec![agent()], vec![]);
    mocks
        .remove_worktree
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("in use").into()));

    let error = mocks.purge(&agent()).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// It can be deleted again.
#[tokio::test]
async fn a_session_whose_files_can_not_be_deleted_is_kept() {
    let mut mocks = Mocks::with_terminals(vec![]);
    mocks.projects.expect_get().times(1).returning(|_| Ok(None));
    mocks
        .attachments
        .expect_delete_by_session()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.purge(&agent()).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
