use super::*;
use cyrano_domain::entities::{
    AgentRunId, Message, MessageId, PermissionRequest, PermissionRequestId, SessionId, ToolCall, ToolCallId,
};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::ports::MockListPendingPermissions;
use cyrano_domain::repositories::{MockMessageRepository, MockToolCallRepository};
use cyrano_domain::value_objects::{Block, Role, ToolCallStatus, ToolKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const CALL: ToolCallId = ToolCallId(Uuid::from_u128(3));

type History = (Vec<Message>, Vec<ToolCall>, Vec<PermissionRequest>);

fn message() -> Message {
    Message {
        id: MessageId(Uuid::from_u128(2)),
        session_id: SESSION,
        role: Role::User,
        blocks: vec![Block::Text { text: "Hi".into() }],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn tool_call() -> ToolCall {
    ToolCall {
        id: CALL,
        session_id: SESSION,
        run_id: AgentRunId(Uuid::from_u128(5)),
        tool_use_id: "t1".into(),
        name: "run_bash".into(),
        kind: ToolKind::Bash,
        input: json!({}),
        output: None,
        status: ToolCallStatus::AwaitingPermission,
        meta: json!({}),
        started_at: OffsetDateTime::UNIX_EPOCH,
        finished_at: None,
    }
}

fn waiting() -> PermissionRequest {
    PermissionRequest {
        id: PermissionRequestId(Uuid::from_u128(4)),
        session_id: SESSION,
        subagent: None,
        tool_call_id: CALL,
        tool: "run_bash".into(),
        kind: ToolKind::Bash,
        summary: "make".into(),
        input: json!({}),
        rule_pattern: None,
    }
}

/// The history of `SESSION`, with a call that waits for the user.
async fn get(tool_calls_kept: StorageResult<Vec<ToolCall>>) -> Result<History, DomainError> {
    let mut messages = MockMessageRepository::default();
    messages
        .expect_list_by_session()
        .with(eq(SESSION))
        .times(1)
        .returning(|_| Ok(vec![message()]));
    let mut tool_calls = MockToolCallRepository::default();
    tool_calls
        .expect_list_by_session()
        .with(eq(SESSION))
        .times(1)
        .return_const(tool_calls_kept);
    let mut pending = MockListPendingPermissions::default();
    pending
        .expect_execute()
        .with(eq(SESSION))
        .times(1)
        .returning(|_| vec![waiting()]);
    let use_case = GetSessionHistoryUseCase::new(GetSessionHistoryUseCaseDeps {
        messages: Arc::new(messages),
        tool_calls: Arc::new(tool_calls),
        pending: Arc::new(pending),
    });
    let request = GetSessionHistoryUseCaseRequest { session_id: SESSION };
    let history = use_case.execute(request).await?;
    Ok((history.messages, history.tool_calls, history.pending))
}

#[tokio::test]
async fn it_has_the_messages_the_tool_calls_and_what_waits_for_the_user() {
    let history = get(Ok(vec![tool_call()])).await;

    assert_eq!(history, Ok((vec![message()], vec![tool_call()], vec![waiting()])));
}

#[tokio::test]
async fn a_history_that_can_not_be_read_whole_is_an_error() {
    let error = get(Err(StorageError::unavailable("disk full")))
        .await
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
