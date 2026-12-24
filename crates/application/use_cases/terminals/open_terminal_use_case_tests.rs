use super::*;
use crate::response::{GetProjectServiceResponse, GetSessionServiceResponse};
use crate::services::{MockGetProjectService, MockGetSessionService};
use cyrano_domain::entities::Session;
use cyrano_domain::exceptions::{StorageError, TerminalError};
use cyrano_domain::ports::{MockCurrentTime, MockGenerateId, MockSpawnShell};
use cyrano_domain::repositories::MockTerminalRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
const AGENT: SessionId = SessionId(Uuid::from_u128(2));
const NEW: TerminalId = TerminalId(Uuid::from_u128(3));
const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);

#[derive(Default)]
struct Mocks {
    get_project: MockGetProjectService,
    get_session: MockGetSessionService,
    terminals: MockTerminalRepository,
    spawn: MockSpawnShell,
    ids: MockGenerateId,
    clock: MockCurrentTime,
}

impl Mocks {
    /// `PROJECT` is in `/code/app`.
    fn with_project() -> Self {
        let mut mocks = Self::default();
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .times(1)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        mocks
    }

    /// With these terminals; the next one is `NEW`.
    fn with_terminals(open: Vec<Terminal>) -> Self {
        let mut mocks = Self::with_project();
        mocks
            .terminals
            .expect_list_by_project()
            .with(eq(PROJECT))
            .times(1)
            .return_const(Ok(open));
        mocks.ids.expect_execute().times(1).return_const(NEW.0);
        mocks.clock.expect_execute().return_const(NOW);
        mocks
    }

    /// The agent asked for works in this worktree, or in the project.
    fn expect_agent(&mut self, worktree_path: Option<&'static str>) {
        self.get_session
            .expect_execute()
            .withf(|request| request.id == AGENT)
            .times(1)
            .returning(move |_| {
                let session = agent(worktree_path);
                Ok(GetSessionServiceResponse { session })
            });
    }

    /// Its shell starts there.
    fn expect_shell(&mut self, cwd: &'static str, cols: u16, rows: u16) {
        self.spawn
            .expect_execute()
            .withf(move |input| {
                (input.id, input.cwd) == (NEW, cwd) && (input.cols, input.rows) == (cols, rows)
            })
            .times(1)
            .returning(|_| Ok(()));
    }

    fn expect_created(&mut self, terminal: &TerminalState) {
        self.terminals
            .expect_create()
            .with(eq(terminal.terminal.clone()))
            .times(1)
            .returning(|_| Ok(()));
    }

    async fn run(self, request: OpenTerminalUseCaseRequest) -> Result<TerminalState, DomainError> {
        let use_case = OpenTerminalUseCase::new(OpenTerminalUseCaseDeps {
            get_project: Arc::new(self.get_project),
            get_session: Arc::new(self.get_session),
            terminals: Arc::new(self.terminals),
            spawn: Arc::new(self.spawn),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        Ok(use_case.execute(request).await?.terminal)
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

fn agent(worktree_path: Option<&str>) -> Session {
    Session {
        branch: Some("agent/fix".into()),
        worktree_path: worktree_path.map(String::from),
        ..Session::new(AGENT, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn terminal(title: &str) -> Terminal {
    Terminal {
        id: TerminalId(Uuid::from_u128(10)),
        project_id: PROJECT,
        title: title.into(),
        branch: None,
        cwd: "/code/app".into(),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// The new terminal, running in this folder.
fn opened(cwd: &str, branch: Option<&str>) -> TerminalState {
    TerminalState {
        terminal: Terminal {
            id: NEW,
            branch: branch.map(String::from),
            cwd: cwd.into(),
            created_at: NOW,
            ..terminal("Terminal 1")
        },
        is_open: true,
    }
}

fn request(in_session: Option<SessionId>) -> OpenTerminalUseCaseRequest {
    OpenTerminalUseCaseRequest {
        project_id: PROJECT,
        in_session,
        cols: 80,
        rows: 24,
    }
}

#[tokio::test]
async fn it_opens_in_the_project() {
    let expected = opened("/code/app", None);
    let mut mocks = Mocks::with_terminals(Vec::new());
    mocks.expect_shell("/code/app", 80, 24);
    mocks.expect_created(&expected);

    let opened = mocks.run(request(None)).await;

    assert_eq!(opened, Ok(expected));
}

#[tokio::test]
async fn it_opens_where_the_agent_works() {
    for (worktree, cwd, branch) in [
        (Some("/wt/a"), "/wt/a", Some("agent/fix")),
        (None, "/code/app", None),
    ] {
        let expected = opened(cwd, branch);
        let mut mocks = Mocks::with_terminals(Vec::new());
        mocks.expect_agent(worktree);
        mocks.expect_shell(cwd, 80, 24);
        mocks.expect_created(&expected);

        let opened = mocks.run(request(Some(AGENT))).await;

        assert_eq!(opened, Ok(expected), "{worktree:?}");
    }
}

#[tokio::test]
async fn it_takes_the_first_number_free_in_its_project() {
    for (open, expected) in [
        (vec!["Terminal 1"], "Terminal 2"),
        // The first one was closed.
        (vec!["Terminal 2"], "Terminal 1"),
        (vec!["Terminal 1", "Terminal 3"], "Terminal 2"),
    ] {
        let mut mocks = Mocks::with_terminals(open.iter().map(|title| terminal(title)).collect());
        mocks.expect_shell("/code/app", 80, 24);
        mocks.terminals.expect_create().times(1).returning(|_| Ok(()));

        let opened = mocks.run(request(None)).await.unwrap();

        assert_eq!(opened.terminal.title, expected, "{open:?}");
    }
}

/// A panel still being laid out has no size.
#[tokio::test]
async fn a_shell_never_starts_without_room() {
    let expected = opened("/code/app", None);
    let mut mocks = Mocks::with_terminals(Vec::new());
    mocks.expect_shell("/code/app", 10, 4);
    mocks.expect_created(&expected);
    let request = OpenTerminalUseCaseRequest {
        cols: 0,
        rows: 0,
        ..request(None)
    };

    let opened = mocks.run(request).await;

    assert_eq!(opened, Ok(expected));
}

#[tokio::test]
async fn without_its_project_nothing_opens() {
    let mut mocks = Mocks::default();
    mocks
        .get_project
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "project not found")));

    let error = mocks.run(request(None)).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[tokio::test]
async fn without_its_agent_nothing_opens() {
    let mut mocks = Mocks::with_project();
    mocks
        .get_session
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));

    let error = mocks.run(request(Some(AGENT))).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[tokio::test]
async fn a_terminal_that_can_not_be_saved_has_no_shell() {
    let mut mocks = Mocks::with_terminals(Vec::new());
    mocks
        .terminals
        .expect_create()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.run(request(None)).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_terminal_whose_shell_does_not_start_is_not_kept() {
    for deleted in [Ok(()), Err(StorageError::unavailable("disk full"))] {
        let mut mocks = Mocks::with_terminals(Vec::new());
        mocks.terminals.expect_create().returning(|_| Ok(()));
        mocks
            .spawn
            .expect_execute()
            .times(1)
            .returning(|_| Err(TerminalError::failed("no shell")));
        mocks
            .terminals
            .expect_delete()
            .with(eq(NEW))
            .times(1)
            .return_const(deleted);

        let error = mocks.run(request(None)).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::Unavailable);
        assert!(error.message.contains("no shell"), "{error}");
    }
}
