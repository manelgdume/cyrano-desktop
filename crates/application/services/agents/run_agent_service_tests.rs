use super::*;
use crate::response::{
    BuildAgentRequestServiceResponse, GetProjectServiceResponse, GetSessionServiceResponse,
    PrepareWorktreeServiceResponse, ResolveModelServiceResponse, RunToolCallsServiceResponse,
    StreamAgentTurnServiceResponse, UpdateSessionServiceResponse,
};
use crate::services::{
    MockBuildAgentRequestService, MockGetProjectService, MockGetSessionService, MockPrepareWorktreeService,
    MockResolveModelService, MockRunMomentHooksService, MockRunToolCallsService, MockSaveAgentRunService,
    MockStreamAgentTurnService, MockUpdateSessionService,
};
use cyrano_domain::entities::{AgentRunId, LlmRequest, ProjectId, PromptAttachments, ToolCallId};
use cyrano_domain::exceptions::{GitError, GitResult, ProviderError, StorageError};
use cyrano_domain::ports::{MockCurrentTime, MockEmitEvent, MockGenerateId, MockSaveCheckpoint};
use cyrano_domain::repositories::{MockMessageRepository, MockToolCallRepository};
use cyrano_domain::value_objects::{AgentRunState, Effort, ToolCallStatus, ToolKind, Usage};
use mockall::predicate::eq;
use mockall::Sequence;
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));
const PROMPT: MessageId = MessageId(Uuid::from_u128(3));
const RUN: AgentRunId = AgentRunId(Uuid::from_u128(5));
const REPLY: MessageId = MessageId(Uuid::from_u128(4));
/// When the user wrote the prompt.
const SENT: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);
const NOW: OffsetDateTime = SENT.saturating_add(Duration::HOUR);

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    update_session: MockUpdateSessionService,
    get_project: MockGetProjectService,
    messages: MockMessageRepository,
    tool_calls: MockToolCallRepository,
    resolve_model: MockResolveModelService,
    build_request: MockBuildAgentRequestService,
    stream_turn: MockStreamAgentTurnService,
    run_tools: MockRunToolCallsService,
    save_run: MockSaveAgentRunService,
    worktrees: MockPrepareWorktreeService,
    checkpoints: MockSaveCheckpoint,
    run_hooks: MockRunMomentHooksService,
    events: MockEmitEvent,
    ids: MockGenerateId,
    clock: MockCurrentTime,
}

impl Mocks {
    /// A run up to where the model is asked: `session()`, in its worktree, after `prompt()`.
    fn at_work() -> Self {
        let mut mocks = Self::on(session());
        mocks.expect_worktree();
        mocks.expect_checkpoint(Ok(()));
        mocks
    }

    /// A session, and what every run does with it.
    fn on(session: Session) -> Self {
        let mut mocks = Self::default();
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .returning(move |_| {
                Ok(GetSessionServiceResponse {
                    session: session.clone(),
                })
            });
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .times(1)
            .returning(|_| Ok(GetProjectServiceResponse { project: project() }));
        mocks
            .resolve_model
            .expect_execute()
            .returning(|_| Ok(ResolveModelServiceResponse { model: model() }));
        mocks.ids.expect_execute().return_const(REPLY.0);
        mocks.clock.expect_execute().return_const(NOW);
        mocks
    }

    fn expect_worktree(&mut self) {
        self.worktrees
            .expect_execute()
            .withf(|request| {
                request.session.id == SESSION && *request.project == project() && request.start.is_none()
            })
            .times(1)
            .returning(|request| {
                Ok(PrepareWorktreeServiceResponse {
                    session: request.session,
                })
            });
    }

    /// The files are saved as they were before `prompt()`, and then the hooks for the start run.
    fn expect_checkpoint(&mut self, end: GitResult<()>) {
        let mut order = Sequence::new();
        let name = CheckpointName::before_message(SESSION, PROMPT);
        self.checkpoints
            .expect_execute()
            .withf(move |input| input.dir == "/wt/a" && input.name == name.as_str())
            .times(1)
            .in_sequence(&mut order)
            .return_const(end);
        self.run_hooks
            .expect_execute()
            .with(eq(RunMomentHooksServiceRequest {
                run_id: RUN,
                session_id: SESSION,
                moment: RunMoment::Started,
            }))
            .times(1)
            .in_sequence(&mut order)
            .return_const(());
    }

    /// The model is asked once, about `session()`, and answers this.
    fn expect_turn(&mut self, turn: LlmTurn) {
        self.expect_request();
        self.stream_turn
            .expect_execute()
            .withf(|input| {
                (input.session_id, input.billed_session_id, input.run_id) == (SESSION, SESSION, RUN)
                    && *input.model == model()
                    && input.request == llm_request()
            })
            .times(1)
            .return_once(|_| {
                Ok(StreamAgentTurnServiceResponse {
                    turn: AgentTurn::Finished(turn),
                })
            });
    }

    fn expect_request(&mut self) {
        self.build_request
            .expect_execute()
            .withf(|input| {
                *input.session == session()
                    && *input.project == project()
                    && (input.workdir, input.model) == ("/wt/a", &model())
            })
            .times(1)
            .returning(|_| {
                Ok(BuildAgentRequestServiceResponse {
                    request: llm_request(),
                })
            });
    }

    /// The model answers this, which goes to the conversation, with the size it has now.
    fn expect_reply(&mut self, blocks: Vec<Block>, stop: StopReason) {
        self.expect_turn(turn(blocks.clone(), stop));
        self.expect_message(reply(blocks));
        self.expect_measured();
    }

    /// The message is saved and announced.
    fn expect_message(&mut self, message: Message) {
        self.messages
            .expect_create()
            .with(eq(message.clone()))
            .times(1)
            .returning(|_| Ok(()));
        self.expect_event(DomainEvent::MessageAdded(message));
    }

    /// The run is saved with the tokens of `turn()`.
    fn expect_measured(&mut self) {
        let measured = AgentRun {
            context_tokens: 110,
            ..run()
        };
        self.save_run
            .expect_execute()
            .withf(move |request| *request.run == measured)
            .times(1)
            .returning(|_| Ok(()));
    }

    fn expect_event(&mut self, event: DomainEvent) {
        self.events
            .expect_execute()
            .with(eq(event))
            .times(1)
            .return_const(());
    }

    /// The tools of the reply run, and end the turn or not.
    fn expect_tools(&mut self, blocks: Vec<Block>, turn_end: Option<TurnEnd>) {
        self.run_tools
            .expect_execute()
            .withf(move |request| {
                let context = request.context;
                request.run.id == RUN
                    && *request.message == reply(blocks.clone())
                    && (context.root, context.session.id) == ("/wt/a", SESSION)
                    && *context.project == project()
            })
            .times(1)
            .returning(move |_| Ok(RunToolCallsServiceResponse { turn_end }));
    }

    /// How the run ended.
    async fn run(self) -> AgentRunEnd {
        let service = RunAgentService::new(RunAgentServiceDeps {
            get_session: Arc::new(self.get_session),
            update_session: Arc::new(self.update_session),
            get_project: Arc::new(self.get_project),
            messages: Arc::new(self.messages),
            tool_calls: Arc::new(self.tool_calls),
            resolve_model: Arc::new(self.resolve_model),
            build_request: Arc::new(self.build_request),
            stream_turn: Arc::new(self.stream_turn),
            run_tools: Arc::new(self.run_tools),
            save_run: Arc::new(self.save_run),
            worktrees: Arc::new(self.worktrees),
            checkpoints: Arc::new(self.checkpoints),
            run_hooks: Arc::new(self.run_hooks),
            events: Arc::new(self.events),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        service.execute(RunAgentServiceRequest { run: run() }).await.end
    }
}

fn project() -> Project {
    Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap()
}

/// It has just started, on `prompt()`.
fn run() -> AgentRun {
    AgentRun {
        state: AgentRunState::Running,
        started_at: Some(SENT),
        ..AgentRun::new(RUN, SESSION, PROMPT, SENT)
    }
}

fn model() -> ModelRef {
    ModelRef::new("anthropic", "claude-opus-5-5")
}

/// It works in `/wt/a`, on `model()`.
fn session() -> Session {
    Session {
        worktree_path: Some("/wt/a".into()),
        model: Some(model()),
        ..Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn message(id: MessageId, role: Role, blocks: Vec<Block>) -> Message {
    Message {
        id,
        session_id: SESSION,
        role,
        blocks,
        model: None,
        usage: None,
        provider_state: None,
        created_at: NOW,
    }
}

fn prompt() -> Message {
    Message {
        created_at: SENT,
        ..message(PROMPT, Role::User, text("Fix it"))
    }
}

/// The reply as it is kept.
fn reply(blocks: Vec<Block>) -> Message {
    Message {
        model: Some(model()),
        usage: Some(usage()),
        ..message(REPLY, Role::Assistant, blocks)
    }
}

/// The message that answers the call of `bash()` without running it.
fn not_run(reason: &str) -> Message {
    let result = Block::ToolResult {
        tool_use_id: "1".into(),
        content: reason.into(),
        is_error: true,
    };
    message(REPLY, Role::User, vec![result])
}

fn text(text: &str) -> Vec<Block> {
    vec![Block::Text { text: text.into() }]
}

fn bash() -> Vec<Block> {
    vec![Block::ToolUse {
        id: "1".into(),
        name: "bash".into(),
        input: json!({"command": "make"}),
    }]
}

fn usage() -> Usage {
    Usage {
        input_tokens: 100,
        output_tokens: 10,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
    }
}

fn turn(blocks: Vec<Block>, stop: StopReason) -> LlmTurn {
    LlmTurn {
        blocks,
        stop,
        usage: usage(),
        calls: Vec::new(),
        served_by: None,
        provider_state: None,
    }
}

fn llm_request() -> LlmRequest {
    LlmRequest {
        model: model(),
        system: "Be brief.".into(),
        messages: vec![prompt()],
        attachments: PromptAttachments::default(),
        tools: Vec::new(),
        max_tokens: 1,
        effort: Effort::High,
        fast: false,
        compact_at: None,
    }
}

fn tool_call(kind: ToolKind, status: ToolCallStatus) -> ToolCall {
    ToolCall {
        id: ToolCallId(Uuid::nil()),
        session_id: SESSION,
        run_id: RUN,
        tool_use_id: "1".into(),
        name: "a tool".into(),
        kind,
        input: json!({}),
        output: None,
        status,
        meta: Value::Null,
        started_at: NOW,
        finished_at: None,
    }
}

// ---- how a turn ends

/// How the run ends when the model ends its turn after this tool call.
async fn end_of_turn(call: ToolCall) -> AgentRunEnd {
    let mut mocks = Mocks::at_work();
    mocks.expect_reply(text("Done."), StopReason::EndTurn);
    mocks
        .tool_calls
        .expect_list_by_run()
        .with(eq(RUN))
        .times(1)
        .return_once(|_| Ok(vec![call]));
    mocks.run().await
}

#[tokio::test]
async fn a_turn_that_edited_files_is_ready_for_review() {
    let edit = tool_call(ToolKind::Edit, ToolCallStatus::Done);

    let end = end_of_turn(edit).await;

    assert_eq!(end, AgentRunEnd::ReadyForReview);
}

#[tokio::test]
async fn a_turn_without_edits_waits_for_the_user() {
    let (done, failed) = (ToolCallStatus::Done, ToolCallStatus::Error);
    for (case, call) in [
        ("a read", tool_call(ToolKind::Read, done)),
        ("an edit that failed", tool_call(ToolKind::Edit, failed)),
    ] {
        let end = end_of_turn(call).await;

        assert_eq!(end, AgentRunEnd::Replied, "{case}");
    }
}

#[tokio::test]
async fn a_refusal_ends_the_turn_and_stays_out_of_the_conversation() {
    for reason in [Some("unsafe".to_string()), None] {
        let mut mocks = Mocks::at_work();
        mocks.expect_turn(turn(text("I can't"), StopReason::Refusal(reason.clone())));

        let end = mocks.run().await;

        assert_eq!(end, AgentRunEnd::Declined { reason });
    }
}

/// Its last call may be incomplete.
#[tokio::test]
async fn a_reply_that_is_cut_off_runs_no_tools_and_says_so() {
    let mut mocks = Mocks::at_work();
    mocks.expect_reply(bash(), StopReason::MaxTokens);
    mocks.expect_message(not_run(
        "The reply was cut off before this call was complete, so it did not run.",
    ));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::OutputLimit);
}

/// Providers want a result for each call.
#[tokio::test]
async fn a_reply_that_ends_for_another_reason_leaves_its_calls_answered() {
    let mut mocks = Mocks::at_work();
    mocks.expect_reply(bash(), StopReason::Other("pause".into()));
    mocks.expect_message(not_run("This call did not run."));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Replied);
}

#[tokio::test]
async fn an_empty_reply_is_not_kept() {
    let mut mocks = Mocks::at_work();
    mocks.expect_turn(turn(vec![], StopReason::Other("nothing".into())));
    mocks.expect_measured();

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Replied);
}

// ---- the loop

#[tokio::test]
async fn after_the_tools_the_model_goes_on() {
    let mut mocks = Mocks::at_work();
    mocks.expect_reply(bash(), StopReason::ToolUse);
    mocks.expect_tools(bash(), None);
    mocks.expect_reply(text("It builds."), StopReason::Other("done".into()));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Replied);
}

#[tokio::test]
async fn a_plan_waits_for_the_user() {
    let mut mocks = Mocks::at_work();
    mocks.expect_reply(bash(), StopReason::ToolUse);
    mocks.expect_tools(bash(), Some(TurnEnd::PlanPresented));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::PlanPresented);
}

#[tokio::test]
async fn an_agent_that_does_not_end_is_paused() {
    let mut mocks = Mocks::at_work();
    mocks
        .build_request
        .expect_execute()
        .times(MAX_STEPS)
        .returning(|_| {
            Ok(BuildAgentRequestServiceResponse {
                request: llm_request(),
            })
        });
    mocks
        .stream_turn
        .expect_execute()
        .times(MAX_STEPS)
        .returning(|_| {
            Ok(StreamAgentTurnServiceResponse {
                turn: AgentTurn::Finished(turn(vec![], StopReason::ToolUse)),
            })
        });
    mocks.save_run.expect_execute().returning(|_| Ok(()));
    mocks
        .run_tools
        .expect_execute()
        .times(MAX_STEPS)
        .returning(|_| Ok(RunToolCallsServiceResponse { turn_end: None }));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::StepLimit);
}

// ---- the model

/// Changing the default later does not change this session.
#[tokio::test]
async fn a_session_on_the_default_model_keeps_the_one_it_starts_with() {
    let new = Session {
        model: None,
        ..session()
    };
    let mut mocks = Mocks::on(new);
    mocks.expect_worktree();
    mocks.expect_checkpoint(Ok(()));
    mocks.resolve_model = MockResolveModelService::default();
    mocks
        .resolve_model
        .expect_execute()
        .withf(|request| request.session_model.is_none())
        .times(1)
        .returning(|_| Ok(ResolveModelServiceResponse { model: model() }));
    let changes = SessionChanges {
        model: Change::Set(model()),
        ..SessionChanges::default()
    };
    mocks
        .update_session
        .expect_execute()
        .withf(move |request| request.session_id == SESSION && request.changes == changes)
        .times(1)
        .returning(|_| Ok(UpdateSessionServiceResponse { session: session() }));
    mocks.expect_turn(turn(vec![], StopReason::Refusal(None)));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Declined { reason: None });
}

#[tokio::test]
async fn a_session_with_a_model_runs_on_it() {
    let mut mocks = Mocks::at_work();
    mocks.resolve_model = MockResolveModelService::default();
    mocks
        .resolve_model
        .expect_execute()
        .withf(|request| request.session_model == Some(&model()))
        .times(1)
        .returning(|_| Ok(ResolveModelServiceResponse { model: model() }));
    mocks.expect_reply(text("Done."), StopReason::Other("done".into()));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Replied);
}

/// A fallback may have taken over.
#[tokio::test]
async fn a_reply_says_which_model_wrote_it() {
    let mut mocks = Mocks::at_work();
    mocks.expect_turn(LlmTurn {
        served_by: Some("claude-sonnet-5".into()),
        ..turn(text("Done."), StopReason::Other("done".into()))
    });
    mocks.expect_message(Message {
        model: Some(ModelRef::new("anthropic", "claude-sonnet-5")),
        ..reply(text("Done."))
    });
    mocks.expect_measured();

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Replied);
}

// ---- the checkpoint

/// Projects outside git have none.
#[tokio::test]
async fn without_a_checkpoint_the_run_goes_on() {
    let mut mocks = Mocks::on(session());
    mocks.expect_worktree();
    mocks.expect_checkpoint(Err(GitError::command_failed("not a git repository")));
    mocks.expect_reply(text("Done."), StopReason::Other("done".into()));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Replied);
}

// ---- stops and failures

/// The model is asked once, and the user stops the agent meanwhile. It had written this.
fn stopped_after(written: Vec<Block>) -> Mocks {
    let mut mocks = Mocks::at_work();
    mocks.expect_request();
    mocks.stream_turn.expect_execute().times(1).return_once(|_| {
        Ok(StreamAgentTurnServiceResponse {
            turn: AgentTurn::Stopped(written),
        })
    });
    mocks
}

#[tokio::test]
async fn what_the_agent_had_written_when_it_was_stopped_stays() {
    let mut mocks = stopped_after(text("I will first"));
    mocks.expect_message(Message {
        usage: None,
        ..reply(text("I will first"))
    });

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Stopped);
}

#[tokio::test]
async fn an_agent_stopped_before_it_writes_leaves_no_message() {
    let mocks = stopped_after(vec![]);

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Stopped);
}

#[tokio::test]
async fn a_run_stopped_during_the_tools_ends() {
    let mut mocks = Mocks::at_work();
    mocks.expect_reply(bash(), StopReason::ToolUse);
    mocks.expect_tools(bash(), Some(TurnEnd::Stopped));

    let end = mocks.run().await;

    assert_eq!(end, AgentRunEnd::Stopped);
}

#[tokio::test]
async fn a_model_that_fails_ends_the_run_and_says_why() {
    let mut mocks = Mocks::at_work();
    mocks.expect_request();
    mocks
        .stream_turn
        .expect_execute()
        .times(1)
        .returning(|_| Err(ProviderError::request_failed("it is down").into()));

    let end = mocks.run().await;

    assert_eq!(end, failed("llm failed: it is down"));
}

fn failed(message: &str) -> AgentRunEnd {
    AgentRunEnd::Failed {
        message: message.into(),
    }
}

/// Or it would work on the user's own files.
#[tokio::test]
async fn an_agent_without_its_worktree_does_not_run() {
    let mut mocks = Mocks::on(session());
    mocks
        .worktrees
        .expect_execute()
        .times(1)
        .returning(|_| Err(GitError::command_failed("branch in use").into()));

    let end = mocks.run().await;

    let AgentRunEnd::Failed { message } = end else {
        panic!("{end:?}");
    };
    assert!(message.contains("branch in use"), "{message}");
}

#[tokio::test]
async fn a_reply_that_can_not_be_saved_is_not_announced_and_its_tools_do_not_run() {
    let mut mocks = Mocks::at_work();
    mocks.expect_turn(turn(bash(), StopReason::ToolUse));
    mocks
        .messages
        .expect_create()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let end = mocks.run().await;

    assert_eq!(end, failed("storage failed: disk full"));
}

/// Both were done for its parent, whose files it works in and which pays for it.
#[tokio::test]
async fn a_subagent_gets_no_worktree_nor_checkpoint() {
    let parent = SessionId(Uuid::from_u128(9));
    let mut mocks = Mocks::on(Session {
        parent_id: Some(parent),
        ..session()
    });
    mocks.build_request.expect_execute().times(1).returning(|_| {
        Ok(BuildAgentRequestServiceResponse {
            request: llm_request(),
        })
    });
    mocks
        .stream_turn
        .expect_execute()
        .withf(move |input| (input.session_id, input.billed_session_id) == (SESSION, parent))
        .times(1)
        .returning(|_| {
            Ok(StreamAgentTurnServiceResponse {
                turn: AgentTurn::Stopped(vec![]),
            })
        });

    assert_eq!(mocks.run().await, AgentRunEnd::Stopped);
}
