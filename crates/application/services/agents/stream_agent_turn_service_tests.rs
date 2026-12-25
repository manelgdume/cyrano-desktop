use super::*;
use crate::response::ResolveProviderConfigServiceResponse;
use crate::services::{MockRecordUsageService, MockResolveProviderConfigService};
use cyrano_domain::entities::{
    AgentRunId, BilledCall, LlmRequest, LlmTurn, PromptAttachments, ProviderConfig, SessionId,
};
use cyrano_domain::exceptions::{ProviderError, StorageError};
use cyrano_domain::ports::{MockEmitEvent, MockStreamLlmTurn, MockWaitAgentStopped, MockWaitFor};
use cyrano_domain::value_objects::{Effort, ModelFamily, ModelRef, ProviderKind, StopReason, Usage};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use std::future::{pending, ready};
use tokio::time::timeout;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
/// The session the user sees, whose subagent is `SESSION`.
const PARENT: SessionId = SessionId(Uuid::from_u128(3));
const RUN: AgentRunId = AgentRunId(Uuid::from_u128(2));
/// How long it may take, when something that should end does not.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

fn config() -> ProviderConfig {
    ProviderConfig {
        id: "xai".into(),
        label: "xAI".into(),
        kind: ProviderKind::OpenAiResponses,
        family: ModelFamily::Grok,
        base_url: None,
        api_key: Some("s3cret".into()),
        local: false,
    }
}

fn request() -> LlmRequest {
    LlmRequest {
        model: ModelRef::new("xai", "grok-4.6"),
        system: "Be brief.".into(),
        messages: Vec::new(),
        attachments: PromptAttachments::default(),
        tools: Vec::new(),
        max_tokens: 1,
        effort: Effort::High,
        fast: false,
        compact_at: None,
    }
}

fn reply() -> LlmTurn {
    LlmTurn {
        blocks: vec![Block::Text { text: "Hello".into() }],
        stop: StopReason::EndTurn,
        usage: Usage::default(),
        calls: vec![billed_call()],
        served_by: None,
        provider_state: None,
    }
}

fn billed_call() -> BilledCall {
    BilledCall {
        served_by: None,
        usage: Usage::from_prompt(100, 0, 0, 10),
        fast: false,
        reported_cost: None,
    }
}

/// Notes this for the session the user sees.
fn records(usage: RequestUsage) -> MockRecordUsageService {
    let mut record_usage = MockRecordUsageService::default();
    record_usage
        .expect_execute()
        .withf(move |request| {
            (request.session_id, request.model) == (PARENT, &self::request().model)
                && *request.config == config()
                && request.usage == usage
        })
        .times(1)
        .returning(|_| Ok(()));
    record_usage
}

/// How to reach xAI.
fn provider() -> MockResolveProviderConfigService {
    let mut provider_config = MockResolveProviderConfigService::default();
    provider_config
        .expect_execute()
        .withf(|request| request.provider_id == "xai")
        .times(1)
        .returning(|_| Ok(ResolveProviderConfigServiceResponse { config: config() }));
    provider_config
}

/// Nobody presses "Stop".
fn not_stopped() -> MockWaitAgentStopped {
    let mut wait_stopped = MockWaitAgentStopped::default();
    wait_stopped.expect_execute().returning(|_| Box::pin(pending()));
    wait_stopped
}

async fn stream(
    provider_config: MockResolveProviderConfigService,
    stream: MockStreamLlmTurn,
    record_usage: MockRecordUsageService,
    wait_stopped: MockWaitAgentStopped,
    events: MockEmitEvent,
) -> Result<ModelAnswer, DomainError> {
    let wait_for = MockWaitFor::default();
    ask(
        provider_config,
        stream,
        record_usage,
        wait_stopped,
        wait_for,
        events,
        ReplyUse::Conversation,
    )
    .await
}

async fn ask(
    provider_config: MockResolveProviderConfigService,
    stream: MockStreamLlmTurn,
    record_usage: MockRecordUsageService,
    wait_stopped: MockWaitAgentStopped,
    wait_for: MockWaitFor,
    events: MockEmitEvent,
    reply_use: ReplyUse,
) -> Result<ModelAnswer, DomainError> {
    let service = StreamAgentTurnService::new(StreamAgentTurnServiceDeps {
        provider_config: Arc::new(provider_config),
        stream: Arc::new(stream),
        record_usage: Arc::new(record_usage),
        wait_stopped: Arc::new(wait_stopped),
        wait_for: Arc::new(wait_for),
        events: Arc::new(events),
    });
    let request = StreamAgentTurnServiceRequest {
        session_id: SESSION,
        billed_session_id: PARENT,
        run_id: RUN,
        model: &request().model,
        reply_use,
        request: request(),
    };
    let response = timeout(LIMIT, service.execute(request)).await.expect("it ends")?;
    Ok(response.answer)
}

/// The card of a tool call comes with the finished turn.
#[tokio::test]
async fn the_ui_gets_the_reply_as_it_is_written_but_not_the_tool_calls() {
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute()
        .withf(|input| *input.config == config() && input.request == request())
        .times(1)
        .returning(|input| {
            (input.on_event)(LlmEvent::ThinkingDelta("Hmm".into()));
            (input.on_event)(LlmEvent::ToolUseStarted {
                id: "1".into(),
                name: "bash".into(),
            });
            (input.on_event)(LlmEvent::TextDelta("Hello".into()));
            Box::pin(ready(Ok(reply())))
        });
    let mut order = Sequence::new();
    let mut events = MockEmitEvent::default();
    for (kind, text) in [(DeltaKind::Thinking, "Hmm"), (DeltaKind::Text, "Hello")] {
        events
            .expect_execute()
            .with(eq(DomainEvent::AssistantDelta {
                session_id: SESSION,
                kind,
                text: text.into(),
            }))
            .times(1)
            .in_sequence(&mut order)
            .return_const(());
    }

    let record_usage = records(RequestUsage::Measured(vec![billed_call()]));
    let turn = stream(provider(), llm, record_usage, not_stopped(), events).await;

    assert_eq!(turn, Ok(ModelAnswer::Turn(AgentTurn::Finished(reply()))));
}

/// What is left of a reply that had got to here when the user stopped it. Nobody knows what it
/// used.
async fn stopped_after(deltas: Vec<LlmEvent>) -> Result<ModelAnswer, DomainError> {
    let (written, stop) = tokio::sync::watch::channel(false);
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute().returning(move |input| {
        for delta in &deltas {
            (input.on_event)(delta.clone());
        }
        written.send_replace(true);
        Box::pin(pending())
    });
    let mut wait_stopped = MockWaitAgentStopped::default();
    wait_stopped
        .expect_execute()
        .with(eq(RUN))
        .times(1)
        .returning(move |_| {
            let mut stop = stop.clone();
            Box::pin(async move {
                stop.wait_for(|written| *written).await.unwrap();
            })
        });
    let mut events = MockEmitEvent::default();
    events.expect_execute().return_const(());
    let record_usage = records(RequestUsage::Unmeasured);
    stream(provider(), llm, record_usage, wait_stopped, events).await
}

#[tokio::test]
async fn stop_cuts_the_reply_and_keeps_what_was_written() {
    let deltas = vec![
        LlmEvent::ThinkingDelta("Hmm".into()),
        LlmEvent::TextDelta("I will ".into()),
        LlmEvent::TextDelta("first".into()),
    ];

    let turn = stopped_after(deltas).await;

    let written = vec![
        Block::Thinking {
            text: "Hmm".into(),
            duration_ms: None,
        },
        Block::Text {
            text: "I will first".into(),
        },
    ];
    assert_eq!(turn, Ok(ModelAnswer::Turn(AgentTurn::Stopped(written))));
}

/// The model would get a message that says nothing.
#[tokio::test]
async fn a_reply_that_is_only_thinking_is_not_kept() {
    let deltas = vec![LlmEvent::ThinkingDelta("Hmm".into())];

    let turn = stopped_after(deltas).await;

    assert_eq!(turn, Ok(ModelAnswer::Turn(AgentTurn::Stopped(vec![]))));
}

#[tokio::test]
async fn a_run_that_was_already_stopped_asks_the_model_for_nothing() {
    let mut wait_stopped = MockWaitAgentStopped::default();
    wait_stopped
        .expect_execute()
        .with(eq(RUN))
        .times(1)
        .returning(|_| Box::pin(ready(())));
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute()
        .returning(|_| Box::pin(async { panic!("it was asked") }));

    let turn = stream(
        provider(),
        llm,
        MockRecordUsageService::default(),
        wait_stopped,
        MockEmitEvent::default(),
    )
    .await;

    assert_eq!(turn, Ok(ModelAnswer::Turn(AgentTurn::Stopped(vec![]))));
}

/// What it had answered by then is billed; a request it refused is not.
#[tokio::test]
async fn a_provider_that_fails_says_why() {
    let call = LlmEvent::ToolUseStarted {
        id: "1".into(),
        name: "bash".into(),
    };
    for (answered, record_usage) in [
        (None, MockRecordUsageService::default()),
        (Some(call), records(RequestUsage::Unmeasured)),
    ] {
        let mut llm = MockStreamLlmTurn::default();
        llm.expect_execute().times(1).returning(move |input| {
            if let Some(event) = answered.clone() {
                (input.on_event)(event);
            }
            Box::pin(ready(Err(ProviderError::request_failed("xAI is down"))))
        });

        let error = stream(
            provider(),
            llm,
            record_usage,
            not_stopped(),
            MockEmitEvent::default(),
        )
        .await
        .unwrap_err();

        assert_eq!(error.kind, ErrorKind::Unavailable);
        assert!(error.message.contains("xAI is down"), "{error}");
    }
}

#[tokio::test]
async fn a_reply_is_not_lost_because_its_cost_cannot_be_noted() {
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute()
        .times(1)
        .returning(|_| Box::pin(ready(Ok(reply()))));
    let mut record_usage = MockRecordUsageService::default();
    record_usage
        .expect_execute()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("the disk is full").into()));

    let turn = stream(
        provider(),
        llm,
        record_usage,
        not_stopped(),
        MockEmitEvent::default(),
    )
    .await;

    assert_eq!(turn, Ok(ModelAnswer::Turn(AgentTurn::Finished(reply()))));
}

#[tokio::test]
async fn a_provider_that_is_gone_is_not_asked() {
    let mut provider_config = MockResolveProviderConfigService::default();
    provider_config
        .expect_execute()
        .times(1)
        .returning(|_| Err(ProviderError::NotFound("xai".into()).into()));

    let error = stream(
        provider_config,
        MockStreamLlmTurn::default(),
        MockRecordUsageService::default(),
        MockWaitAgentStopped::default(),
        MockEmitEvent::default(),
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

// ---- a provider that is busy

fn busy(retry_after: Option<u64>) -> ProviderError {
    ProviderError::Temporary {
        reason: "overloaded".into(),
        retry_after: retry_after.map(Duration::from_secs),
    }
}

/// It fails with each of these, and then answers `reply()`.
fn failing_with(errors: Vec<ProviderError>) -> MockStreamLlmTurn {
    let mut order = Sequence::new();
    let mut llm = MockStreamLlmTurn::default();
    for error in errors {
        llm.expect_execute()
            .times(1)
            .in_sequence(&mut order)
            .return_once(|_| Box::pin(ready(Err(error))));
    }
    llm.expect_execute().returning(|_| Box::pin(ready(Ok(reply()))));
    llm
}

/// Waits of these seconds, in this order.
fn waits(seconds: &[u64]) -> MockWaitFor {
    let mut order = Sequence::new();
    let mut wait_for = MockWaitFor::default();
    for seconds in seconds {
        wait_for
            .expect_execute()
            .with(eq(Duration::from_secs(*seconds)))
            .times(1)
            .in_sequence(&mut order)
            .return_const(());
    }
    wait_for
}

async fn answer_after(errors: Vec<ProviderError>, seconds: &[u64]) -> Result<ModelAnswer, DomainError> {
    let mut record_usage = MockRecordUsageService::default();
    record_usage.expect_execute().returning(|_| Ok(()));
    let mut events = MockEmitEvent::default();
    events.expect_execute().times(seconds.len()).return_const(());
    let (llm, wait_for) = (failing_with(errors), waits(seconds));
    let reply_use = ReplyUse::Conversation;
    ask(
        provider(),
        llm,
        record_usage,
        not_stopped(),
        wait_for,
        events,
        reply_use,
    )
    .await
}

#[tokio::test]
async fn a_busy_provider_is_asked_again_after_a_while() {
    for (errors, seconds) in [
        (vec![busy(None)], vec![2]),
        (vec![busy(None), busy(None), busy(None)], vec![2, 4, 8]),
        (vec![busy(Some(20)), busy(Some(1))], vec![20, 4]),
    ] {
        let answer = answer_after(errors, &seconds).await;

        assert_eq!(
            answer,
            Ok(ModelAnswer::Turn(AgentTurn::Finished(reply()))),
            "{seconds:?}"
        );
    }
}

#[tokio::test]
async fn it_gives_up_when_the_provider_stays_busy_or_asks_for_too_long() {
    for (errors, seconds) in [
        (vec![busy(None); 6], vec![2, 4, 8, 16, 30]),
        (vec![busy(Some(3_600))], vec![]),
    ] {
        let error = answer_after(errors, &seconds).await.unwrap_err();

        assert_eq!(error.message, "llm failed: overloaded", "{seconds:?}");
    }
}

#[tokio::test]
async fn the_user_sees_why_it_waits() {
    let mut events = MockEmitEvent::default();
    events
        .expect_execute()
        .with(eq(DomainEvent::AgentActivityChanged {
            session_id: SESSION,
            activity: AgentActivity::Retrying {
                retry: 1,
                retries: 5,
                wait_ms: 2_000,
                reason: "overloaded".into(),
            },
        }))
        .times(1)
        .return_const(());
    let mut record_usage = MockRecordUsageService::default();
    record_usage.expect_execute().returning(|_| Ok(()));
    let (llm, wait_for) = (failing_with(vec![busy(None)]), waits(&[2]));
    let reply_use = ReplyUse::Conversation;

    let answer = ask(
        provider(),
        llm,
        record_usage,
        not_stopped(),
        wait_for,
        events,
        reply_use,
    )
    .await;

    assert!(answer.is_ok());
}

#[tokio::test]
async fn stop_ends_the_wait() {
    let mut order = Sequence::new();
    let mut wait_stopped = MockWaitAgentStopped::default();
    wait_stopped
        .expect_execute()
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Box::pin(pending()));
    wait_stopped
        .expect_execute()
        .times(1)
        .in_sequence(&mut order)
        .returning(|_| Box::pin(ready(())));
    let mut events = MockEmitEvent::default();
    events.expect_execute().return_const(());
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute()
        .times(1)
        .returning(|_| Box::pin(ready(Err(busy(None)))));

    let answer = stream(
        provider(),
        llm,
        MockRecordUsageService::default(),
        wait_stopped,
        events,
    )
    .await;

    assert_eq!(answer, Ok(ModelAnswer::Turn(AgentTurn::Stopped(vec![]))));
}

/// It is not running, and the user should know at once.
#[tokio::test]
async fn a_local_server_is_not_asked_again() {
    let mut local = MockResolveProviderConfigService::default();
    local.expect_execute().times(1).returning(|_| {
        let config = ProviderConfig {
            local: true,
            ..config()
        };
        Ok(ResolveProviderConfigServiceResponse { config })
    });
    let llm = failing_with(vec![busy(None)]);

    let answer = stream(
        local,
        llm,
        MockRecordUsageService::default(),
        not_stopped(),
        MockEmitEvent::default(),
    )
    .await;

    assert_eq!(answer.unwrap_err().kind, ErrorKind::Unavailable);
}

#[tokio::test]
async fn a_conversation_that_does_not_fit_is_an_answer() {
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute()
        .times(1)
        .returning(|_| Box::pin(ready(Err(ProviderError::ContextExceeded("too long".into())))));

    let answer = stream(
        provider(),
        llm,
        MockRecordUsageService::default(),
        not_stopped(),
        MockEmitEvent::default(),
    )
    .await;

    assert_eq!(answer, Ok(ModelAnswer::ContextExceeded("too long".into())));
}

#[tokio::test]
async fn the_user_does_not_see_a_summary_as_it_is_written() {
    let mut llm = MockStreamLlmTurn::default();
    llm.expect_execute().times(1).returning(|input| {
        (input.on_event)(LlmEvent::TextDelta("Hello".into()));
        Box::pin(ready(Ok(reply())))
    });
    let record_usage = records(RequestUsage::Measured(vec![billed_call()]));
    let (wait_for, events) = (MockWaitFor::default(), MockEmitEvent::default());
    let reply_use = ReplyUse::Summary;

    let answer = ask(
        provider(),
        llm,
        record_usage,
        not_stopped(),
        wait_for,
        events,
        reply_use,
    )
    .await;

    assert_eq!(answer, Ok(ModelAnswer::Turn(AgentTurn::Finished(reply()))));
}
