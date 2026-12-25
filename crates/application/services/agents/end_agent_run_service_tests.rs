use super::*;
use crate::response::{GetProjectServiceResponse, GetSessionServiceResponse};
use crate::services::{MockGetProjectService, MockGetSessionService, MockSaveAgentRunService};
use cyrano_domain::entities::{MessageId, Project, ProjectId, Session, SessionId, ToolCall, ToolCallId};
use cyrano_domain::exceptions::{GitError, GitResult, StorageError};
use cyrano_domain::ports::{
    MockCurrentTime, MockDropSessionPermissions, MockEmitEvent, MockReleaseAgentSlot, MockSaveCheckpoint,
    MockStopSessionCommands,
};
use cyrano_domain::repositories::{MockAgentRunRepository, MockToolCallRepository};
use cyrano_domain::value_objects::{AgentRunState, ToolCallStatus, ToolKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use serde_json::Value;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const RUN: AgentRunId = AgentRunId(Uuid::from_u128(1));
const SESSION: SessionId = SessionId(Uuid::from_u128(2));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(3));
const PROMPT: MessageId = MessageId(Uuid::from_u128(4));
const LATER: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);

#[derive(Default)]
struct Mocks {
    runs: MockAgentRunRepository,
    save_run: MockSaveAgentRunService,
    tool_calls: MockToolCallRepository,
    get_session: MockGetSessionService,
    get_project: MockGetProjectService,
    checkpoints: MockSaveCheckpoint,
    drop_permissions: MockDropSessionPermissions,
    stop_commands: MockStopSessionCommands,
    release_slot: MockReleaseAgentSlot,
    events: MockEmitEvent,
    order: Sequence,
}

impl Mocks {
    /// The run that is stored. Its slot is freed, whatever happens.
    fn with_run(run: Option<AgentRun>) -> Self {
        let mut mocks = Self::default();
        mocks
            .runs
            .expect_get()
            .with(eq(RUN))
            .times(1)
            .return_const(Ok(run));
        mocks
            .release_slot
            .expect_execute()
            .with(eq(RUN))
            .times(1)
            .return_const(());
        mocks
    }

    /// A run at work that made these calls.
    fn at_work(calls: Vec<ToolCall>) -> Self {
        Self::at_work_with_checkpoint(calls, Ok(()))
    }

    /// The files of its worktree are saved with this result.
    fn at_work_with_checkpoint(calls: Vec<ToolCall>, saved: GitResult<()>) -> Self {
        let mut mocks = Self::with_run(Some(run(AgentRunState::Running)));
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .times(1)
            .returning(|_| Ok(GetSessionServiceResponse { session: session() }));
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .times(1)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        mocks.expect_commands_stopped();
        let name = CheckpointName::after_message(SESSION, PROMPT);
        mocks
            .checkpoints
            .expect_execute()
            .withf(move |input| input.dir == "/wt/a" && input.name == name.as_str())
            .times(1)
            .in_sequence(&mut mocks.order)
            .return_const(saved);
        mocks
            .drop_permissions
            .expect_execute()
            .with(eq(SESSION))
            .times(1)
            .return_const(());
        mocks
            .tool_calls
            .expect_list_by_run()
            .with(eq(RUN))
            .times(1)
            .return_const(Ok(calls));
        mocks
    }

    /// Before the files are saved: nothing goes on changing them.
    fn expect_commands_stopped(&mut self) {
        self.stop_commands
            .expect_execute()
            .with(eq(SESSION))
            .times(1)
            .in_sequence(&mut self.order)
            .return_const(());
    }

    fn expect_ended(&mut self, end: AgentRunEnd) {
        let ended = AgentRun {
            updated_at: LATER,
            ..run(AgentRunState::Ended(end))
        };
        self.save_run
            .expect_execute()
            .withf(move |request| *request.run == ended)
            .times(1)
            .in_sequence(&mut self.order)
            .returning(|_| Ok(()));
    }

    /// Ends the run, at `LATER`.
    async fn end(self, end: AgentRunEnd) -> Result<(), DomainError> {
        let mut clock = MockCurrentTime::default();
        clock.expect_execute().return_const(LATER);
        let service = EndAgentRunService::new(EndAgentRunServiceDeps {
            runs: Arc::new(self.runs),
            save_run: Arc::new(self.save_run),
            tool_calls: Arc::new(self.tool_calls),
            get_session: Arc::new(self.get_session),
            get_project: Arc::new(self.get_project),
            checkpoints: Arc::new(self.checkpoints),
            drop_permissions: Arc::new(self.drop_permissions),
            stop_commands: Arc::new(self.stop_commands),
            release_slot: Arc::new(self.release_slot),
            events: Arc::new(self.events),
            clock: Arc::new(clock),
        });
        service
            .execute(EndAgentRunServiceRequest { run_id: RUN, end })
            .await
    }
}

fn run(state: AgentRunState) -> AgentRun {
    AgentRun {
        state,
        ..AgentRun::new(RUN, SESSION, PROMPT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn session() -> Session {
    Session {
        worktree_path: Some("/wt/a".into()),
        ..Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

fn call(status: ToolCallStatus) -> ToolCall {
    ToolCall {
        id: ToolCallId(Uuid::nil()),
        session_id: SESSION,
        run_id: RUN,
        tool_use_id: "1".into(),
        name: "bash".into(),
        kind: ToolKind::Bash,
        input: Value::Null,
        output: None,
        status,
        meta: Value::Null,
        started_at: OffsetDateTime::UNIX_EPOCH,
        finished_at: None,
    }
}

#[tokio::test]
async fn a_run_is_saved_with_how_it_ended() {
    let mut mocks = Mocks::at_work(vec![call(ToolCallStatus::Done)]);
    mocks.expect_ended(AgentRunEnd::Replied);

    let ended = mocks.end(AgentRunEnd::Replied).await;

    assert_eq!(ended, Ok(()));
}

#[tokio::test]
async fn the_calls_it_left_open_end_saying_why() {
    for (end, reason) in [
        (
            AgentRunEnd::Interrupted,
            "Interrupted: the app closed before this call finished.",
        ),
        (
            AgentRunEnd::Stopped,
            "Interrupted: the agent ended before this call finished.",
        ),
    ] {
        let interrupted = ToolCall {
            status: ToolCallStatus::Error,
            output: Some(reason.into()),
            finished_at: Some(LATER),
            ..call(ToolCallStatus::Running)
        };
        let mut mocks = Mocks::at_work(vec![call(ToolCallStatus::Running), call(ToolCallStatus::Denied)]);
        mocks
            .tool_calls
            .expect_save()
            .with(eq(interrupted.clone()))
            .times(1)
            .returning(|_| Ok(()));
        mocks
            .events
            .expect_execute()
            .with(eq(DomainEvent::ToolCallUpdated(interrupted)))
            .times(1)
            .return_const(());
        mocks.expect_ended(end.clone());

        let ended = mocks.end(end).await;

        assert_eq!(ended, Ok(()));
    }
}

/// Projects outside git have none.
#[tokio::test]
async fn a_run_ends_without_a_checkpoint_too() {
    let failure = Err(GitError::command_failed("not a git repository"));
    let mut mocks = Mocks::at_work_with_checkpoint(Vec::new(), failure);
    mocks.expect_ended(AgentRunEnd::Replied);

    let ended = mocks.end(AgentRunEnd::Replied).await;

    assert_eq!(ended, Ok(()));
}

/// The next launch finds it still going and tries again. Its slot is free: `with_run` checks it.
#[tokio::test]
async fn a_run_whose_calls_can_not_end_does_not_end_but_frees_its_slot() {
    let mut mocks = Mocks::at_work(vec![call(ToolCallStatus::Running)]);
    mocks
        .tool_calls
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.end(AgentRunEnd::Stopped).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// Its session was deleted.
#[tokio::test]
async fn a_run_that_is_gone_frees_its_slot() {
    let mocks = Mocks::with_run(None);

    let error = mocks.end(AgentRunEnd::Stopped).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

/// Its parent's checkpoint, saved later, has what it changed.
#[tokio::test]
async fn the_run_of_a_subagent_ends_without_a_checkpoint() {
    let mut mocks = Mocks::with_run(Some(run(AgentRunState::Running)));
    mocks.get_session.expect_execute().times(1).returning(|_| {
        Ok(GetSessionServiceResponse {
            session: Session {
                parent_id: Some(SessionId(Uuid::from_u128(9))),
                ..session()
            },
        })
    });
    mocks.drop_permissions.expect_execute().return_const(());
    mocks.expect_commands_stopped();
    mocks.tool_calls.expect_list_by_run().returning(|_| Ok(vec![]));
    mocks.expect_ended(AgentRunEnd::ReadyForReview);

    let ended = mocks.end(AgentRunEnd::ReadyForReview).await;

    assert_eq!(ended, Ok(()));
}
