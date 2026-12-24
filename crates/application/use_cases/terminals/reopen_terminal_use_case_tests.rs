use super::*;
use cyrano_domain::entities::{ProjectId, Terminal, TerminalId};
use cyrano_domain::exceptions::TerminalResult;
use cyrano_domain::ports::{MockIsShellOpen, MockSpawnShell};
use cyrano_domain::repositories::MockTerminalRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    terminals: MockTerminalRepository,
    is_open: MockIsShellOpen,
    spawn: MockSpawnShell,
}

impl Mocks {
    /// `TERMINAL` is this, or is gone.
    fn with_terminal(found: Option<Terminal>) -> Self {
        let mut mocks = Self::default();
        mocks
            .terminals
            .expect_get()
            .with(eq(TERMINAL))
            .times(1)
            .return_const(Ok(found));
        mocks
    }

    /// Whether its shell is still there.
    fn expect_shell_open(&mut self, open: bool) {
        self.is_open
            .expect_execute()
            .with(eq(TERMINAL))
            .times(1)
            .return_const(open);
    }

    /// Its shell is asked for in its folder, with this room.
    fn expect_spawn(&mut self, cols: u16, rows: u16, spawned: TerminalResult<()>) {
        self.spawn
            .expect_execute()
            .withf(move |input| {
                (input.id, input.cwd) == (TERMINAL, "/wt/a") && (input.cols, input.rows) == (cols, rows)
            })
            .times(1)
            .return_const(spawned);
    }

    async fn run(self, cols: u16, rows: u16) -> Result<TerminalState, DomainError> {
        let use_case = ReopenTerminalUseCase::new(ReopenTerminalUseCaseDeps {
            terminals: Arc::new(self.terminals),
            is_open: Arc::new(self.is_open),
            spawn: Arc::new(self.spawn),
        });
        let id = TERMINAL;
        let response = use_case
            .execute(ReopenTerminalUseCaseRequest { id, cols, rows })
            .await?;
        Ok(response.terminal)
    }
}

fn terminal() -> Terminal {
    Terminal {
        id: TERMINAL,
        project_id: ProjectId(Uuid::nil()),
        title: "Terminal 1".into(),
        branch: None,
        cwd: "/wt/a".into(),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn open() -> TerminalState {
    TerminalState {
        terminal: terminal(),
        is_open: true,
    }
}

#[tokio::test]
async fn one_whose_shell_exited_gets_another_in_its_folder() {
    // A panel still being laid out has no size.
    for ((cols, rows), (given_cols, given_rows)) in [((80, 24), (80, 24)), ((0, 0), (10, 4))] {
        let mut mocks = Mocks::with_terminal(Some(terminal()));
        mocks.expect_shell_open(false);
        mocks.expect_spawn(given_cols, given_rows, Ok(()));

        let reopened = mocks.run(cols, rows).await;

        assert_eq!(reopened, Ok(open()), "{cols} x {rows}");
    }
}

#[tokio::test]
async fn one_whose_shell_is_still_open_keeps_it() {
    let mut mocks = Mocks::with_terminal(Some(terminal()));
    mocks.expect_shell_open(true);

    let reopened = mocks.run(80, 24).await;

    assert_eq!(reopened, Ok(open()));
}

#[tokio::test]
async fn a_shell_that_does_not_start_says_why() {
    let mut mocks = Mocks::with_terminal(Some(terminal()));
    mocks.expect_shell_open(false);
    mocks.expect_spawn(80, 24, Err(TerminalError::failed("no shell")));

    let error = mocks.run(80, 24).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert!(error.message.contains("no shell"), "{error}");
}

#[tokio::test]
async fn a_terminal_that_was_closed_is_not_found() {
    let mocks = Mocks::with_terminal(None);

    let error = mocks.run(80, 24).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
