use super::*;
use crate::response::{GetSessionServiceResponse, UpdateSessionServiceResponse};
use crate::services::{MockGetSessionService, MockUpdateSessionService};
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, ProjectId, Session};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::repositories::MockAgentRunRepository;
use cyrano_domain::value_objects::{AgentMode, ModelRef};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    update_session: MockUpdateSessionService,
    runs: MockAgentRunRepository,
}

impl Mocks {
    /// `SESSION` is like this.
    fn with_session(session: Session) -> Self {
        let mut mocks = Self::default();
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .times(1)
            .returning(move |_| {
                let session = session.clone();
                Ok(GetSessionServiceResponse { session })
            });
        mocks
    }

    /// Its agent has worked, or not.
    fn expect_last_run(&mut self, run: Option<AgentRun>) {
        self.runs
            .expect_get_last()
            .with(eq(SESSION))
            .times(1)
            .return_const(Ok(run));
    }

    /// This changes in it, or not. Then it is `renamed()`.
    fn expect_update(&mut self, changes: SessionChanges, updated: Result<(), DomainError>) {
        self.update_session
            .expect_execute()
            .withf(move |request| request.session_id == SESSION && request.changes == changes)
            .times(1)
            .returning(move |_| {
                updated.clone()?;
                Ok(UpdateSessionServiceResponse { session: renamed() })
            });
    }

    async fn update(self, changes: SessionChanges) -> Result<Session, DomainError> {
        let use_case = UpdateSessionUseCase::new(UpdateSessionUseCaseDeps {
            get_session: Arc::new(self.get_session),
            update_session: Arc::new(self.update_session),
            runs: Arc::new(self.runs),
        });
        let request = UpdateSessionUseCaseRequest {
            session_id: SESSION,
            changes,
        };
        Ok(use_case.execute(request).await?.session)
    }
}

fn new_session() -> Session {
    Session::new(SESSION, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

fn renamed() -> Session {
    Session {
        title: "Login".into(),
        ..new_session()
    }
}

fn title(title: &str) -> SessionChanges {
    SessionChanges {
        title: Some(title.into()),
        ..SessionChanges::default()
    }
}

fn base_branch(base_branch: Change<&str>) -> SessionChanges {
    SessionChanges {
        base_branch: base_branch.map(String::from),
        ..SessionChanges::default()
    }
}

#[tokio::test]
async fn what_the_user_picks_is_changed_and_nothing_else() {
    let picked = SessionChanges {
        model: Change::Set(ModelRef::new("openai", "gpt")),
        agent_mode: Some(AgentMode::Plan),
        effort: Change::Reset,
        fast: Some(true),
        compact_at: Change::Set(100_000),
        ..title("Login")
    };
    let mut mocks = Mocks::default();
    mocks.expect_update(picked.clone(), Ok(()));

    let updated = mocks.update(picked).await;

    assert_eq!(updated, Ok(renamed()));
}

#[tokio::test]
async fn the_title_and_the_base_branch_are_stored_without_spaces_around() {
    let mut mocks = Mocks::with_session(new_session());
    mocks.expect_last_run(None);
    mocks.expect_update(
        SessionChanges {
            title: Some("Login".into()),
            ..base_branch(Change::Set("origin/develop"))
        },
        Ok(()),
    );

    let updated = mocks
        .update(SessionChanges {
            title: Some(" Login ".into()),
            ..base_branch(Change::Set(" origin/develop "))
        })
        .await;

    assert_eq!(updated, Ok(renamed()));
}

#[tokio::test]
async fn a_title_has_from_1_to_120_characters() {
    let longest = "ñ".repeat(120);
    let mut mocks = Mocks::default();
    mocks.expect_update(title(&longest), Ok(()));
    assert_eq!(mocks.update(title(&longest)).await, Ok(renamed()));

    for refused in ["", "  ", &format!("{longest}ñ")] {
        let error = Mocks::default().update(title(refused)).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{refused:?}");
        assert!(error.message.contains("session.title"), "{error}");
    }
}

#[tokio::test]
async fn a_base_that_is_not_a_branch_name_is_refused() {
    let mut mocks = Mocks::with_session(new_session());
    mocks.expect_last_run(None);

    let error = mocks
        .update(base_branch(Change::Set("--exec=x")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error.message.contains("`--exec=x` is not a branch name"),
        "{error}"
    );
}

#[tokio::test]
async fn the_base_branch_is_fixed_once_the_worktree_exists_or_the_agent_started() {
    let with_worktree = Session {
        worktree_path: Some("/wt/a".into()),
        ..new_session()
    };
    let run = AgentRun::new(
        AgentRunId(Uuid::nil()),
        SESSION,
        MessageId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    );
    for change in [Change::Set("main"), Change::Reset] {
        let has_worktree = Mocks::with_session(with_worktree.clone());
        let mut started = Mocks::with_session(new_session());
        started.expect_last_run(Some(run.clone()));

        for (case, mocks) in [("with a worktree", has_worktree), ("started", started)] {
            let error = mocks.update(base_branch(change.clone())).await.unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{case}");
            assert!(error.message.contains("already exists"), "{case}: {error}");
        }
    }
}

#[tokio::test]
async fn a_change_that_can_not_be_stored_is_told() {
    let mut mocks = Mocks::default();
    mocks.expect_update(title("Login"), Err(StorageError::unavailable("disk full").into()));

    let error = mocks.update(title("Login")).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
