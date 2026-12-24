use super::*;
use crate::response::RunAgentServiceResponse;
use crate::services::{MockEndAgentRunService, MockRunAgentService};
use cyrano_domain::entities::{ProjectId, ToolCallId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::{
    MockCurrentTime, MockEmitEvent, MockGenerateId, MockRegisterSubagentRun, MockReleaseAgentSlot,
};
use cyrano_domain::repositories::{
    MockAgentRunRepository, MockMessageRepository, MockSessionRepository, MockToolCallRepository,
};
use cyrano_domain::value_objects::{
    AgentMode, AgentRunState, ModelRef, SubagentAccess, SubagentTask, ToolCallStatus, ToolKind,
};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

const PARENT: SessionId = SessionId(Uuid::from_u128(1));
const PARENT_RUN: AgentRunId = AgentRunId(Uuid::from_u128(2));
const CALL: ToolCallId = ToolCallId(Uuid::from_u128(3));
/// It has the id of the call.
const SUBAGENT: SessionId = SessionId(CALL.0);
/// Every id that is made: of the prompt and of the run.
const NEW: Uuid = Uuid::from_u128(4);
const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

#[derive(Default)]
struct Mocks {
    runner: MockRunAgentService,
    end_run: MockEndAgentRunService,
    sessions: MockSessionRepository,
    runs: MockAgentRunRepository,
    messages: MockMessageRepository,
    tool_calls: MockToolCallRepository,
    register: MockRegisterSubagentRun,
    release_slot: MockReleaseAgentSlot,
    events: MockEmitEvent,
}

impl Mocks {
    /// The run of the subagent is registered under its parent's.
    fn registered() -> Self {
        let mut mocks = Self::default();
        mocks
            .runs
            .expect_get_last()
            .with(eq(PARENT))
            .times(1)
            .returning(|_| Ok(Some(run(PARENT_RUN, PARENT))));
        mocks
            .register
            .expect_execute()
            .with(eq(RegisterSubagentRunInput {
                run_id: AgentRunId(NEW),
                parent_run_id: PARENT_RUN,
            }))
            .times(1)
            .return_const(());
        mocks
    }

    /// Its session and its run are stored, and shown.
    fn started(access: SubagentAccess) -> Self {
        let mut mocks = Self::registered();
        mocks
            .sessions
            .expect_create()
            .with(eq(subagent(access)))
            .times(1)
            .returning(|_| Ok(()));
        mocks
            .runs
            .expect_create()
            .with(eq(run(AgentRunId(NEW), SUBAGENT)), eq(prompt()))
            .times(1)
            .returning(|_, _| Ok(()));
        for event in [
            DomainEvent::MessageAdded(prompt()),
            DomainEvent::AgentRunUpdated(run(AgentRunId(NEW), SUBAGENT)),
        ] {
            mocks
                .events
                .expect_execute()
                .with(eq(event))
                .times(1)
                .return_const(());
        }
        mocks
    }

    fn expect_ended(&mut self, end: AgentRunEnd) {
        self.end_run
            .expect_execute()
            .withf(move |request| request.run_id == AgentRunId(NEW) && request.end == end)
            .times(1)
            .returning(|_| Ok(()));
    }

    /// It works, and ends like this, after saying and calling this.
    fn expect_work(&mut self, end: AgentRunEnd, said: Vec<Message>, calls: Vec<ToolCall>) {
        let ended = end.clone();
        self.runner
            .expect_execute()
            .withf(|request| request.run == run(AgentRunId(NEW), SUBAGENT))
            .times(1)
            .return_once(|_| RunAgentServiceResponse { end });
        self.expect_ended(ended);
        self.messages
            .expect_list_by_session()
            .with(eq(SUBAGENT))
            .times(1)
            .return_const(Ok(said));
        self.tool_calls
            .expect_list_by_run()
            .with(eq(AgentRunId(NEW)))
            .times(1)
            .return_const(Ok(calls));
    }

    async fn run(self, access: SubagentAccess) -> Result<SubagentReport, DomainError> {
        let (mut ids, mut clock) = (MockGenerateId::default(), MockCurrentTime::default());
        ids.expect_execute().return_const(NEW);
        clock.expect_execute().return_const(NOW);
        let service = RunSubagentService::new(RunSubagentServiceDeps {
            runner: Arc::new(self.runner),
            end_run: Arc::new(self.end_run),
            sessions: Arc::new(self.sessions),
            runs: Arc::new(self.runs),
            messages: Arc::new(self.messages),
            tool_calls: Arc::new(self.tool_calls),
            register: Arc::new(self.register),
            release_slot: Arc::new(self.release_slot),
            events: Arc::new(self.events),
            ids: Arc::new(ids),
            clock: Arc::new(clock),
        });
        let task = SubagentTask {
            title: "Find uses".into(),
            prompt: "Find who calls it.".into(),
            access,
        };
        let input = RunSubagentInput {
            parent: &parent(),
            call_id: CALL,
            task,
        };
        service.execute(input).await
    }
}

fn parent() -> Session {
    Session {
        branch: Some("agent/fix".into()),
        worktree_path: Some("/wt/a".into()),
        model: Some(ModelRef::new("anthropic", "claude-opus-5-5")),
        fast: true,
        compact_at: Some(100_000),
        ..Session::new(PARENT, ProjectId(Uuid::nil()), NOW)
    }
}

/// It works where its parent does, and with the same model.
fn subagent(access: SubagentAccess) -> Session {
    Session {
        id: SUBAGENT,
        parent_id: Some(PARENT),
        title: "Find uses".into(),
        agent_mode: access.agent_mode(),
        ..parent()
    }
}

/// One at work.
fn run(id: AgentRunId, session_id: SessionId) -> AgentRun {
    AgentRun {
        state: AgentRunState::Running,
        started_at: Some(NOW),
        ..AgentRun::new(id, session_id, MessageId(NEW), NOW)
    }
}

fn prompt() -> Message {
    Message {
        id: MessageId(NEW),
        session_id: SUBAGENT,
        role: Role::User,
        blocks: vec![Block::Text {
            text: "Find who calls it.".into(),
        }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: NOW,
    }
}

/// A reply that took 110 tokens.
fn reply(text: &str) -> Message {
    let usage = Usage {
        input_tokens: 60,
        output_tokens: 10,
        cache_read_tokens: 30,
        cache_write_tokens: 10,
    };
    Message {
        role: Role::Assistant,
        blocks: vec![Block::Text { text: text.into() }],
        usage: Some(usage),
        ..prompt()
    }
}

fn edit() -> ToolCall {
    ToolCall {
        id: CALL,
        session_id: SUBAGENT,
        run_id: AgentRunId(NEW),
        tool_use_id: "1".into(),
        name: "edit_file".into(),
        kind: ToolKind::Edit,
        input: Value::Null,
        output: None,
        status: ToolCallStatus::Done,
        meta: Value::Null,
        started_at: NOW,
        finished_at: None,
    }
}

#[tokio::test]
async fn a_subagent_works_in_its_parents_files_and_gives_back_its_last_reply() {
    let mut mocks = Mocks::started(SubagentAccess::Edit);
    let said = vec![prompt(), reply("Looking…"), reply("Two callers.")];
    mocks.expect_work(AgentRunEnd::ReadyForReview, said, vec![edit()]);

    let report = mocks.run(SubagentAccess::Edit).await;

    let expected = SubagentReport {
        end: AgentRunEnd::ReadyForReview,
        text: Some("Two callers.".into()),
        edited: true,
        tokens: 220,
    };
    assert_eq!(report, Ok(expected));
}

#[tokio::test]
async fn one_that_only_reads_works_in_ask_mode_and_may_end_without_a_word() {
    let mut mocks = Mocks::started(SubagentAccess::Read);
    assert_eq!(subagent(SubagentAccess::Read).agent_mode, AgentMode::Ask);
    mocks.expect_work(AgentRunEnd::Stopped, vec![prompt()], vec![]);

    let report = mocks.run(SubagentAccess::Read).await;

    let expected = SubagentReport {
        end: AgentRunEnd::Stopped,
        text: None,
        edited: false,
        tokens: 0,
    };
    assert_eq!(report, Ok(expected));
}

#[tokio::test]
async fn a_subagent_that_can_not_be_stored_whole_leaves_nothing() {
    let mut mocks = Mocks::registered();
    mocks.sessions.expect_create().times(1).returning(|_| Ok(()));
    mocks
        .runs
        .expect_create()
        .times(1)
        .returning(|_, _| Err(StorageError::unavailable("disk full")));
    mocks
        .sessions
        .expect_delete()
        .with(eq(SUBAGENT))
        .times(1)
        .returning(|_| Ok(()));
    mocks
        .release_slot
        .expect_execute()
        .with(eq(AgentRunId(NEW)))
        .times(1)
        .return_const(());

    let error = mocks.run(SubagentAccess::Read).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_panic_ends_the_run_of_the_subagent_as_a_failure() {
    let mut mocks = Mocks::started(SubagentAccess::Read);
    mocks
        .runner
        .expect_execute()
        .times(1)
        .returning(|_| panic!("a bug"));
    mocks
        .end_run
        .expect_execute()
        .withf(|request| matches!(request.end, AgentRunEnd::Failed { .. }))
        .times(1)
        .returning(|_| Ok(()));
    mocks.messages.expect_list_by_session().returning(|_| Ok(vec![]));
    mocks.tool_calls.expect_list_by_run().returning(|_| Ok(vec![]));

    let report = mocks.run(SubagentAccess::Read).await.unwrap();

    assert!(matches!(report.end, AgentRunEnd::Failed { .. }), "{report:?}");
}
