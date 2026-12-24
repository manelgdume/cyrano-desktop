use super::*;
use crate::response::{GetProjectServiceResponse, StopAgentsServiceResponse};
use crate::services::{MockGetProjectService, MockPurgeSessionService, MockStopAgentsService};
use cyrano_domain::entities::{Project, SessionId, Terminal, TerminalId};
use cyrano_domain::exceptions::TerminalError;
use cyrano_domain::ports::MockKillShell;
use cyrano_domain::repositories::{MockProjectRepository, MockSessionRepository, MockTerminalRepository};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use time::OffsetDateTime;
use uuid::Uuid;

const API: ProjectId = ProjectId(Uuid::from_u128(100));
const WEB: ProjectId = ProjectId(Uuid::from_u128(200));
const TERMINAL: TerminalId = TerminalId(Uuid::from_u128(1));
const AGENT: SessionId = SessionId(Uuid::from_u128(2));
const ARCHIVED: SessionId = SessionId(Uuid::from_u128(3));
const OF_WEB: SessionId = SessionId(Uuid::from_u128(4));

#[derive(Default)]
struct Mocks {
    get_project: MockGetProjectService,
    projects: MockProjectRepository,
    sessions: MockSessionRepository,
    terminals: MockTerminalRepository,
    stop_agents: MockStopAgentsService,
    purge: MockPurgeSessionService,
    kill_shell: MockKillShell,
    order: Sequence,
}

impl Mocks {
    /// `API` has an agent and another one archived; `WEB` has agents too. The agents of `API`
    /// stop, and then its sessions are read again.
    fn with_projects() -> Self {
        let mut mocks = Self::default();
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == API)
            .times(1)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        mocks.expect_agents_listed();
        mocks
            .stop_agents
            .expect_execute()
            .withf(|request| request.session_ids == [AGENT])
            .times(1)
            .in_sequence(&mut mocks.order)
            .returning(|_| Ok(StopAgentsServiceResponse { stopped: 1 }));
        mocks.expect_agents_listed();
        mocks
            .sessions
            .expect_list_archived()
            .times(1)
            .returning(|| Ok(vec![agent(ARCHIVED, API), agent(OF_WEB, WEB)]));
        mocks
    }

    fn expect_agents_listed(&mut self) {
        self.sessions
            .expect_list_active()
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|| Ok(vec![agent(AGENT, API), agent(OF_WEB, WEB)]));
    }

    /// The next session to go.
    fn expect_purged(&mut self, id: SessionId, purged: Result<(), DomainError>) {
        self.purge
            .expect_execute()
            .withf(move |request| request.session.id == id)
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(purged);
    }

    async fn run(self) -> Result<(), DomainError> {
        let use_case = DeleteProjectUseCase::new(DeleteProjectUseCaseDeps {
            get_project: Arc::new(self.get_project),
            projects: Arc::new(self.projects),
            sessions: Arc::new(self.sessions),
            terminals: Arc::new(self.terminals),
            stop_agents: Arc::new(self.stop_agents),
            purge: Arc::new(self.purge),
            kill_shell: Arc::new(self.kill_shell),
        });
        use_case.execute(DeleteProjectUseCaseRequest { id: API }).await
    }
}

fn project() -> Project {
    Project::new(API, "api", "/code/api", OffsetDateTime::UNIX_EPOCH).unwrap()
}

fn agent(id: SessionId, project_id: ProjectId) -> Session {
    Session::new(id, project_id, OffsetDateTime::UNIX_EPOCH)
}

fn terminal() -> Terminal {
    Terminal {
        id: TERMINAL,
        project_id: API,
        title: "Terminal 1".into(),
        branch: None,
        cwd: "/code/api".into(),
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

#[tokio::test]
async fn its_agents_stop_and_go_then_its_shells_and_the_project_last() {
    let mut mocks = Mocks::with_projects();
    mocks.expect_purged(AGENT, Ok(()));
    mocks.expect_purged(ARCHIVED, Ok(()));
    mocks
        .terminals
        .expect_list_by_project()
        .with(eq(API))
        .times(1)
        .returning(|_| Ok(vec![terminal()]));
    mocks
        .kill_shell
        .expect_execute()
        .with(eq(TERMINAL))
        .times(1)
        .in_sequence(&mut mocks.order)
        .returning(|_| Err(TerminalError::failed("no such shell")));
    mocks
        .projects
        .expect_delete()
        .with(eq(API))
        .times(1)
        .in_sequence(&mut mocks.order)
        .returning(|_| Ok(()));

    let result = mocks.run().await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_session_that_can_not_be_deleted_keeps_the_project_and_the_rest() {
    let mut mocks = Mocks::with_projects();
    let in_use = DomainError::new(ErrorKind::Unavailable, "the worktree is in use");
    mocks.expect_purged(AGENT, Err(in_use.clone()));

    let result = mocks.run().await;

    assert_eq!(result, Err(in_use));
}

#[tokio::test]
async fn a_project_that_does_not_exist_is_not_found() {
    let mut mocks = Mocks::default();
    mocks
        .get_project
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "project not found")));

    let error = mocks.run().await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}
