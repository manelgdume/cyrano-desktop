use super::*;
use crate::response::{
    AuthorizeToolCallServiceResponse, ExecuteToolServiceResponse, StoreAttachmentsServiceResponse,
};
use crate::services::{MockAuthorizeToolCallService, MockExecuteToolService, MockStoreAttachmentsService};
use cyrano_domain::entities::{
    AgentRunId, Attachment, AttachmentId, NewAttachment, PermissionRuleId, Project, ProjectId, Session,
    SessionId,
};
use cyrano_domain::exceptions::{SessionError, StorageError};
use cyrano_domain::ports::{MockCurrentTime, MockEmitEvent, MockGenerateId, MockWaitAgentStopped};
use cyrano_domain::repositories::{
    MockMessageRepository, MockPermissionRuleRepository, MockToolCallRepository,
};
use cyrano_domain::value_objects::{AttachmentFormat, ToolKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use serde_json::json;
use std::future::{pending, ready};
use std::sync::atomic::{AtomicUsize, Ordering};
use time::{Duration, OffsetDateTime};
use tokio::time::timeout;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(2));
const RUN: AgentRunId = AgentRunId(Uuid::from_u128(5));
const CALL: ToolCallId = ToolCallId(Uuid::from_u128(3));
const RESULTS: MessageId = MessageId(Uuid::from_u128(4));
const START: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;
const END: OffsetDateTime = START.saturating_add(Duration::HOUR);
/// How long it may take, when something that should end does not.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Default)]
struct Mocks {
    rules: MockPermissionRuleRepository,
    tool_calls: MockToolCallRepository,
    messages: MockMessageRepository,
    authorize: MockAuthorizeToolCallService,
    executor: MockExecuteToolService,
    store_attachments: MockStoreAttachmentsService,
    wait_stopped: MockWaitAgentStopped,
    events: MockEmitEvent,
    ids: MockGenerateId,
    clock: MockCurrentTime,
}

impl Mocks {
    /// Without rules, in a run that nobody stops. No files are said to change.
    fn at_work() -> Self {
        let mut mocks = Self::default();
        mocks.rules.expect_list().returning(|| Ok(vec![]));
        mocks
            .wait_stopped
            .expect_execute()
            .returning(|_| Box::pin(pending()));
        mocks
            .events
            .expect_execute()
            .withf(|event| !matches!(event, DomainEvent::ChangesUpdated { .. }))
            .return_const(());
        mocks.ids.expect_execute().return_const(CALL.0);
        mocks.clock.expect_execute().return_const(START);
        mocks
    }

    /// The call with this id goes through these statuses.
    fn expect_saved(&mut self, id: &'static str, statuses: &[ToolCallStatus]) {
        let mut order = Sequence::new();
        for status in statuses.iter().copied() {
            self.tool_calls
                .expect_save()
                .withf(move |call| call.tool_use_id == id && call.status == status)
                .times(1)
                .in_sequence(&mut order)
                .returning(|_| Ok(()));
        }
    }

    /// What the check says of the call with this id.
    fn expect_authorized(&mut self, id: &'static str, authorization: Authorization) {
        self.authorize
            .expect_execute()
            .withf(move |request| request.run.id == RUN && request.call.tool_use_id == id)
            .times(1)
            .return_once(|_| Ok(AuthorizeToolCallServiceResponse { authorization }));
    }

    /// The tool runs once, and ends like this.
    fn expect_run(&mut self, name: &'static str, outcome: ToolOutcome) {
        self.executor
            .expect_execute()
            .withf(move |request| request.name == name)
            .times(1)
            .return_once(|_| Box::pin(ready(ExecuteToolServiceResponse { outcome })));
    }

    /// Every result goes to the conversation in one message.
    fn expect_results(&mut self, blocks: Vec<Block>) {
        self.messages
            .expect_create()
            .withf(move |message| message.blocks == blocks)
            .times(1)
            .returning(|_| Ok(()));
    }

    /// Runs the calls of a message, each a tool with its input; their ids are "0", "1"…
    async fn run(self, calls: &[(&str, Value)]) -> Result<Option<TurnEnd>, DomainError> {
        let service = RunToolCallsService::new(RunToolCallsServiceDeps {
            rules: Arc::new(self.rules),
            tool_calls: Arc::new(self.tool_calls),
            messages: Arc::new(self.messages),
            authorize: Arc::new(self.authorize),
            executor: Arc::new(self.executor),
            store_attachments: Arc::new(self.store_attachments),
            wait_stopped: Arc::new(self.wait_stopped),
            events: Arc::new(self.events),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        let call = |(index, (name, input)): (usize, &(&str, Value))| Block::ToolUse {
            id: index.to_string(),
            name: name.to_string(),
            input: input.clone(),
        };
        let message = Message {
            role: Role::Assistant,
            ..results(calls.iter().enumerate().map(call).collect())
        };
        let context = ToolContext {
            project: &Project::new(PROJECT, "app", "/code", START).unwrap(),
            session: &Session::new(SESSION, PROJECT, START),
            root: "/wt/a",
        };
        let mut run = AgentRun::new(RUN, SESSION, MessageId(Uuid::nil()), START);
        let request = RunToolCallsServiceRequest {
            run: &mut run,
            context,
            message: &message,
        };
        let response = timeout(LIMIT, service.execute(request)).await.expect("it ends")?;
        Ok(response.turn_end)
    }
}

/// A call of `bash`.
fn make() -> (&'static str, Value) {
    ("bash", json!({"command": "make"}))
}

/// The first call as it is recorded when it starts: `make()`.
fn started_call() -> ToolCall {
    ToolCall {
        id: CALL,
        session_id: SESSION,
        run_id: RUN,
        tool_use_id: "0".into(),
        name: "bash".into(),
        kind: ToolKind::Bash,
        input: json!({"command": "make"}),
        output: None,
        status: ToolCallStatus::Pending,
        meta: Value::Null,
        started_at: START,
        finished_at: None,
    }
}

fn built() -> ToolOutcome {
    ToolOutcome::ok("built", json!({"exit_code": 0}))
}

fn result(id: &str, content: &str, is_error: bool) -> Block {
    Block::ToolResult {
        tool_use_id: id.into(),
        content: content.into(),
        is_error,
        attachments: vec![],
    }
}

/// The message that takes the results to the conversation.
fn results(blocks: Vec<Block>) -> Message {
    Message {
        id: RESULTS,
        session_id: SESSION,
        role: Role::User,
        blocks,
        model: None,
        usage: None,
        provider_state: None,
        created_at: END,
    }
}

/// The call is saved and shown at each step, and then the results.
#[tokio::test]
async fn a_call_is_recorded_as_it_goes_and_its_result_goes_to_the_conversation() {
    let running = ToolCall {
        status: ToolCallStatus::Running,
        ..started_call()
    };
    let done = ToolCall {
        status: ToolCallStatus::Done,
        output: Some("built".into()),
        meta: json!({"exit_code": 0}),
        finished_at: Some(END),
        ..started_call()
    };
    let answer = results(vec![result("0", "built", false)]);
    let mut mocks = Mocks::at_work();
    (mocks.ids, mocks.clock) = Default::default();
    mocks.ids.expect_execute().times(1).return_const(CALL.0);
    mocks.ids.expect_execute().times(1).return_const(RESULTS.0);
    mocks.clock.expect_execute().times(1).return_const(START);
    mocks.clock.expect_execute().return_const(END);
    mocks.events = MockEmitEvent::default();
    let mut order = Sequence::new();
    for call in [started_call(), running, done] {
        mocks
            .tool_calls
            .expect_save()
            .with(eq(call.clone()))
            .times(1)
            .in_sequence(&mut order)
            .returning(|_| Ok(()));
        expect_event(&mut mocks.events, DomainEvent::ToolCallUpdated(call));
    }
    expect_event(&mut mocks.events, changes_updated());
    expect_event(&mut mocks.events, DomainEvent::MessageAdded(answer.clone()));
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.expect_run("bash", built());
    mocks
        .messages
        .expect_create()
        .with(eq(answer))
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Ok(()));

    let turn_end = mocks.run(&[make()]).await;

    assert_eq!(turn_end, Ok(None));
}

fn expect_event(events: &mut MockEmitEvent, event: DomainEvent) {
    events.expect_execute().with(eq(event)).times(1).return_const(());
}

fn changes_updated() -> DomainEvent {
    DomainEvent::ChangesUpdated {
        project_id: PROJECT,
        session_id: Some(SESSION),
    }
}

#[tokio::test]
async fn a_tool_runs_where_the_session_works_with_its_input() {
    let mut mocks = Mocks::at_work();
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks
        .executor
        .expect_execute()
        .withf(|request| {
            let context = request.context;
            (request.name, request.input) == ("list_dir", &json!({"path": "src"}))
                && (context.root, context.session.id, context.project.id) == ("/wt/a", SESSION, PROJECT)
        })
        .times(1)
        .returning(|_| Box::pin(ready(ExecuteToolServiceResponse { outcome: built() })));
    mocks.expect_results(vec![result("0", "built", false)]);

    let turn_end = mocks.run(&[("list_dir", json!({"path": "src"}))]).await;

    assert_eq!(turn_end, Ok(None));
}

#[tokio::test]
async fn a_call_that_fails_or_is_denied_does_not_stop_the_next_ones() {
    let (pending, running) = (ToolCallStatus::Pending, ToolCallStatus::Running);
    let mut mocks = Mocks::at_work();
    mocks.expect_saved("0", &[pending, running, ToolCallStatus::Error]);
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.expect_run("read_file", ToolOutcome::error("no such file"));
    mocks.expect_saved("1", &[pending, ToolCallStatus::Denied]);
    mocks.expect_authorized("1", Authorization::Denied("The user denied this call.".into()));
    mocks.expect_saved("2", &[pending, running, ToolCallStatus::Done]);
    mocks.expect_authorized("2", Authorization::Allowed);
    mocks.expect_run("glob", ToolOutcome::ok("a.rs", Value::Null));
    mocks.expect_results(vec![
        result("0", "no such file", true),
        result("1", "The user denied this call.", true),
        result("2", "a.rs", false),
    ]);

    let calls = [("read_file", json!({})), make(), ("glob", json!({}))];
    let turn_end = mocks.run(&calls).await;

    assert_eq!(turn_end, Ok(None));
}

/// "Stop", pressed at any moment.
fn expect_stop(wait_stopped: &mut MockWaitAgentStopped) {
    *wait_stopped = MockWaitAgentStopped::default();
    wait_stopped
        .expect_execute()
        .with(eq(RUN))
        .times(1)
        .returning(|_| Box::pin(ready(())));
}

#[tokio::test]
async fn stop_cuts_short_a_call_that_is_running_and_the_calls_left_do_not_run() {
    let mut mocks = Mocks::at_work();
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.executor.expect_execute().returning(|_| Box::pin(pending()));
    expect_stop(&mut mocks.wait_stopped);
    mocks.expect_saved(
        "0",
        &[
            ToolCallStatus::Pending,
            ToolCallStatus::Running,
            ToolCallStatus::Error,
        ],
    );
    mocks.expect_results(vec![
        result("0", "Stopped by the user while running.", true),
        result("1", "Stopped by the user before this call ran.", true),
    ]);

    let turn_end = mocks.run(&[("glob", json!({})), make()]).await;

    assert_eq!(turn_end, Ok(Some(TurnEnd::Stopped)));
}

#[tokio::test]
async fn stop_instead_of_an_answer_ends_the_turn() {
    let mut mocks = Mocks::at_work();
    mocks.expect_authorized("0", Authorization::Stopped);
    mocks.expect_saved("0", &[ToolCallStatus::Pending, ToolCallStatus::Denied]);
    mocks.expect_results(vec![
        result("0", "Stopped by the user.", true),
        result("1", "Stopped by the user before this call ran.", true),
    ]);

    let turn_end = mocks.run(&[make(), make()]).await;

    assert_eq!(turn_end, Ok(Some(TurnEnd::Stopped)));
}

/// Even after a plan.
#[tokio::test]
async fn stop_is_how_the_turn_ends_whatever_the_calls_before_said() {
    let plan = ToolOutcome {
        ends_turn: Some(TurnEnd::PlanPresented),
        ..ToolOutcome::ok("shown", Value::Null)
    };
    let mut mocks = Mocks::at_work();
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.expect_run("present_plan", plan);
    mocks.expect_authorized("1", Authorization::Stopped);
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks.messages.expect_create().times(1).returning(|_| Ok(()));

    let turn_end = mocks.run(&[("present_plan", json!({})), make()]).await;

    assert_eq!(turn_end, Ok(Some(TurnEnd::Stopped)));
}

/// Even a command that failed may have changed something.
#[tokio::test]
async fn the_changes_are_looked_at_again_only_after_a_tool_that_may_make_them() {
    for (name, outcome, changes) in [
        ("bash", built(), 1),
        ("bash", ToolOutcome::error("no shell"), 1),
        ("edit_file", built(), 1),
        ("list_dir", built(), 0),
    ] {
        let mut mocks = Mocks::at_work();
        mocks
            .events
            .expect_execute()
            .with(eq(changes_updated()))
            .times(changes)
            .return_const(());
        mocks.expect_authorized("0", Authorization::Allowed);
        mocks.expect_run(name, outcome);
        mocks.tool_calls.expect_save().returning(|_| Ok(()));
        mocks.messages.expect_create().times(1).returning(|_| Ok(()));

        let turn_end = mocks.run(&[(name, json!({}))]).await;

        assert_eq!(turn_end, Ok(None), "{name}");
    }
}

#[tokio::test]
async fn a_rule_that_the_user_adds_counts_for_the_next_calls_of_the_message() {
    let rule = |number| PermissionRule {
        id: PermissionRuleId(Uuid::from_u128(number)),
        tool: "glob".into(),
        pattern: None,
        created_at: START,
    };
    let mut mocks = Mocks::at_work();
    mocks.rules = MockPermissionRuleRepository::default();
    mocks
        .rules
        .expect_list()
        .times(1)
        .returning(move || Ok(vec![rule(1)]));
    mocks
        .authorize
        .expect_execute()
        .withf(move |request| request.call.tool_use_id == "0" && *request.rules == [rule(1)])
        .times(1)
        .returning(move |request| {
            request.rules.push(rule(2));
            Ok(AuthorizeToolCallServiceResponse {
                authorization: Authorization::Allowed,
            })
        });
    mocks
        .authorize
        .expect_execute()
        .withf(move |request| request.call.tool_use_id == "1" && *request.rules == [rule(1), rule(2)])
        .times(1)
        .returning(|_| {
            Ok(AuthorizeToolCallServiceResponse {
                authorization: Authorization::Allowed,
            })
        });
    mocks.expect_run("glob", built());
    mocks.expect_run("glob", built());
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks.messages.expect_create().times(1).returning(|_| Ok(()));

    let turn_end = mocks.run(&[("glob", json!({})), ("glob", json!({}))]).await;

    assert_eq!(turn_end, Ok(None));
}

#[tokio::test]
async fn a_plan_ends_the_turn_once_the_other_calls_have_run() {
    let mut mocks = Mocks::at_work();
    let plan = ToolOutcome {
        ends_turn: Some(TurnEnd::PlanPresented),
        ..ToolOutcome::ok("shown", Value::Null)
    };
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.expect_run("present_plan", plan);
    mocks.expect_authorized("1", Authorization::Allowed);
    mocks.expect_run("glob", ToolOutcome::ok("a.rs", Value::Null));
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks.expect_results(vec![result("0", "shown", false), result("1", "a.rs", false)]);

    let calls = [("present_plan", json!({})), ("glob", json!({}))];
    let turn_end = mocks.run(&calls).await;

    assert_eq!(turn_end, Ok(Some(TurnEnd::PlanPresented)));
}

#[tokio::test]
async fn a_call_that_can_not_be_recorded_does_not_run() {
    let mut mocks = Mocks::at_work();
    mocks
        .tool_calls
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.run(&[make()]).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn results_that_can_not_be_saved_are_not_announced() {
    let mut mocks = Mocks::at_work();
    mocks.events = MockEmitEvent::default();
    mocks
        .events
        .expect_execute()
        .withf(|event| matches!(event, DomainEvent::ToolCallUpdated(_)))
        .return_const(());
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.expect_run("glob", built());
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks
        .messages
        .expect_create()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.run(&[("glob", json!({}))]).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// A call that starts a subagent with this access.
fn subagent(access: &str) -> (&'static str, Value) {
    let input = json!({"title": "Look", "task": "Find it.", "access": access});
    ("spawn_agent", input)
}

/// How many calls were running, at most, when each of these started.
async fn running_at_once(calls: &[(&str, Value)]) -> usize {
    let mut mocks = Mocks::at_work();
    mocks.authorize.expect_execute().returning(|_| {
        Ok(AuthorizeToolCallServiceResponse {
            authorization: Authorization::Allowed,
        })
    });
    let running = Arc::new(AtomicUsize::new(0));
    let most = Arc::new(AtomicUsize::new(0));
    let highest = most.clone();
    mocks.executor.expect_execute().returning(move |_| {
        let (running, highest) = (running.clone(), highest.clone());
        Box::pin(async move {
            highest.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            // Lets the others start, if they may.
            tokio::task::yield_now().await;
            running.fetch_sub(1, Ordering::SeqCst);
            ExecuteToolServiceResponse { outcome: built() }
        })
    });
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks.events = MockEmitEvent::default();
    mocks.events.expect_execute().return_const(());
    mocks.expect_results(
        (0..calls.len())
            .map(|id| result(&id.to_string(), "built", false))
            .collect(),
    );

    mocks.run(calls).await.unwrap();

    most.load(Ordering::SeqCst)
}

#[tokio::test]
async fn only_subagents_that_read_work_at_the_same_time() {
    let read = || subagent("read");
    let edit = || subagent("edit");
    for (calls, expected) in [
        (vec![read(), read(), read()], 3),
        (vec![read(); 6], MAX_PARALLEL_SUBAGENTS),
        (vec![edit(), edit()], 1),
        (vec![read(), edit(), read()], 1),
        (vec![make(), make()], 1),
    ] {
        let names: Vec<_> = calls.iter().map(|(_, input)| input.to_string()).collect();

        assert_eq!(running_at_once(&calls).await, expected, "{names:?}");
    }
}

/// The run does not end while a subagent may still be changing files.
#[tokio::test]
async fn stop_waits_for_the_subagent_to_stop() {
    let mut mocks = Mocks::at_work();
    mocks.wait_stopped = MockWaitAgentStopped::default();
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.expect_run("spawn_agent", ToolOutcome::stopped("Stopped with its report."));
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    mocks.expect_results(vec![
        result("0", "Stopped with its report.", true),
        result("1", "Stopped by the user before this call ran.", true),
    ]);

    let turn_end = mocks.run(&[subagent("edit"), make()]).await;

    assert_eq!(turn_end, Ok(Some(TurnEnd::Stopped)));
}

fn refused(name: &str) -> SessionError {
    SessionError::UnsupportedAttachment(name.into())
}

#[tokio::test]
async fn the_pictures_of_a_tool_are_kept_and_one_that_can_not_be_leaves_a_note() {
    let image = |name: &str| NewAttachment {
        name: name.into(),
        data: vec![1],
    };
    let shown = Attachment {
        id: AttachmentId(Uuid::nil()),
        name: "a.png".into(),
        format: AttachmentFormat::Png,
        size: 1,
    };
    let mut mocks = Mocks::at_work();
    mocks.expect_authorized("0", Authorization::Allowed);
    mocks.tool_calls.expect_save().returning(|_| Ok(()));
    let outcome = ToolOutcome {
        images: vec![image("a.png"), image("b.png")],
        ..ToolOutcome::ok("two", Value::Null)
    };
    mocks.expect_run("read_file", outcome);
    let stored = shown.clone();
    mocks
        .store_attachments
        .expect_execute()
        .times(2)
        .returning(move |request| {
            assert_eq!(request.session_id, SESSION);
            match request.files[0].name.as_str() {
                "a.png" => Ok(StoreAttachmentsServiceResponse {
                    attachments: vec![stored.clone()],
                }),
                name => Err(refused(name).into()),
            }
        });
    mocks.expect_results(vec![Block::ToolResult {
        tool_use_id: "0".into(),
        content: format!("two\n[Image left out: {}]", refused("b.png")),
        is_error: false,
        attachments: vec![shown],
    }]);

    let turn_end = mocks.run(&[("read_file", json!({"path": "a.png"}))]).await;

    assert_eq!(turn_end, Ok(None));
}
