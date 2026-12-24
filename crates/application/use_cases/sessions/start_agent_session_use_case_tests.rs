use super::*;
use crate::response::GetProjectServiceResponse;
use crate::services::MockGetProjectService;
use cyrano_domain::entities::{Project, ProjectId, Settings};
use cyrano_domain::ports::{MockCurrentTime, MockGenerateId};
use cyrano_domain::repositories::{MockSessionRepository, MockSettingsRepository};
use cyrano_domain::value_objects::ModelRef;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT: ProjectId = ProjectId(Uuid::from_u128(1));
/// Its last 8 digits are `1234abcd`.
const NEW: SessionId = SessionId(Uuid::from_u128(0x55_1234_abcd));

#[derive(Default)]
struct Mocks {
    get_project: MockGetProjectService,
    sessions: MockSessionRepository,
    settings: MockSettingsRepository,
    ids: MockGenerateId,
    clock: MockCurrentTime,
}

impl Mocks {
    /// `PROJECT` exists, and new sessions use `default_model`.
    fn with_project() -> Self {
        let mut mocks = Self::default();
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .times(1)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        mocks.settings.expect_get().returning(|| {
            Ok(Settings {
                default_model: Some(default_model()),
                ..Settings::default()
            })
        });
        mocks.ids.expect_execute().return_const(NEW.0);
        mocks
            .clock
            .expect_execute()
            .return_const(OffsetDateTime::UNIX_EPOCH);
        mocks
    }

    /// It is saved like this.
    fn expect_saved(&mut self, session: &Session) {
        self.sessions
            .expect_create()
            .with(eq(session.clone()))
            .times(1)
            .returning(|_| Ok(()));
    }

    async fn start(self, title: Option<&str>, base_branch: Option<&str>) -> Result<Session, DomainError> {
        let use_case = StartAgentSessionUseCase::new(StartAgentSessionUseCaseDeps {
            get_project: Arc::new(self.get_project),
            sessions: Arc::new(self.sessions),
            settings: Arc::new(self.settings),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        let request = StartAgentSessionUseCaseRequest {
            project_id: PROJECT,
            title: title.map(String::from),
            base_branch: base_branch.map(String::from),
        };
        Ok(use_case.execute(request).await?.session)
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

fn default_model() -> ModelRef {
    ModelRef::new("anthropic", "claude-opus-5-5")
}

/// A session without a title of its own.
fn untitled() -> Session {
    Session {
        branch: Some("agent/task-1234abcd".into()),
        model: Some(default_model()),
        ..Session::new(NEW, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

#[tokio::test]
async fn a_new_agent_is_saved_with_the_default_model_and_a_branch_named_after_its_title() {
    let expected = Session {
        title: "Fix login".into(),
        branch: Some("agent/fix-login".into()),
        ..untitled()
    };
    let mut mocks = Mocks::with_project();
    mocks.expect_saved(&expected);

    let started = mocks.start(Some(" Fix login "), None).await;

    assert_eq!(started, Ok(expected));
}

#[tokio::test]
async fn without_a_title_its_branch_is_named_after_its_id() {
    for title in [None, Some("  ")] {
        let mut mocks = Mocks::with_project();
        mocks.expect_saved(&untitled());

        let started = mocks.start(title, None).await;

        assert_eq!(started, Ok(untitled()), "{title:?}");
    }
}

#[tokio::test]
async fn it_keeps_the_base_branch_unless_it_is_blank() {
    for (base_branch, kept) in [(" release/2.0 ", Some("release/2.0")), ("  ", None)] {
        let expected = Session {
            base_branch: kept.map(String::from),
            ..untitled()
        };
        let mut mocks = Mocks::with_project();
        mocks.expect_saved(&expected);

        let started = mocks.start(None, Some(base_branch)).await;

        assert_eq!(started, Ok(expected), "{base_branch:?}");
    }
}

#[tokio::test]
async fn a_base_that_is_not_a_branch_name_is_refused() {
    for name in ["--upload-pack=x", "a..b", "has space", "x:y"] {
        let mocks = Mocks::with_project();

        let error = mocks.start(None, Some(name)).await.unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{name}");
        let reason = format!("`{name}` is not a branch name");
        assert!(error.message.contains(&reason), "{error}");
    }
}

#[tokio::test]
async fn a_project_that_does_not_exist_is_not_found() {
    let mut mocks = Mocks::default();
    mocks
        .get_project
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "project not found")));

    let error = mocks.start(None, None).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
