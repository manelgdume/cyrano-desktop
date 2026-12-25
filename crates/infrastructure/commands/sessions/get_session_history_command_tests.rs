use super::*;
use crate::ipc::IpcErrorKind;
use cyrano_application::response::GetSessionHistoryUseCaseResponse;
use cyrano_application::use_cases::sessions::MockGetSessionHistoryUseCase;
use cyrano_domain::entities::{
    AgentRunId, Attachment, AttachmentId, Message, MessageId, PermissionRequest, PermissionRequestId,
    SessionId, ToolCall, ToolCallId,
};
use cyrano_domain::value_objects::{AttachmentFormat, Block, ModelRef, Role, ToolCallStatus, ToolKind};
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::{json, to_value};
use tauri::test::{mock_app, MockRuntime};
use tauri::{App, Manager};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const OTHER: Uuid = Uuid::from_u128(2);

fn app_with(get_session_history: MockGetSessionHistoryUseCase) -> App<MockRuntime> {
    let app = mock_app();
    app.manage(get_session_history);
    app
}

fn request(session_id: &str) -> GetSessionHistoryCommandRequest {
    GetSessionHistoryCommandRequest {
        session_id: session_id.into(),
    }
}

fn history() -> GetSessionHistoryUseCaseResponse {
    GetSessionHistoryUseCaseResponse {
        messages: Vec::new(),
        tool_calls: Vec::new(),
        pending: Vec::new(),
    }
}

fn message(role: Role, blocks: Vec<Block>) -> Message {
    Message {
        id: MessageId(OTHER),
        session_id: SESSION,
        role,
        blocks,
        model: Some(ModelRef::new("anthropic", "claude-opus-5-5")),
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// One of each kind, as the app knows them.
fn blocks() -> Vec<Block> {
    let logo = Attachment {
        id: AttachmentId(OTHER),
        name: "logo.png".into(),
        format: AttachmentFormat::Png,
        size: 9,
    };
    vec![
        Block::Text { text: "Hi".into() },
        Block::Thinking {
            text: "Hm".into(),
            duration_ms: Some(20),
        },
        Block::ToolUse {
            id: "t1".into(),
            name: "bash".into(),
            input: json!({"command": "ls"}),
        },
        Block::ToolResult {
            tool_use_id: "t1".into(),
            content: "a.rs".into(),
            is_error: false,
            attachments: vec![],
        },
        Block::Attachment { attachment: logo },
    ]
}

fn tool_call(status: ToolCallStatus) -> ToolCall {
    ToolCall {
        id: ToolCallId(OTHER),
        session_id: SESSION,
        run_id: AgentRunId(OTHER),
        tool_use_id: "t1".into(),
        name: "bash".into(),
        kind: ToolKind::Bash,
        input: json!({"command": "ls"}),
        output: Some("a.rs".into()),
        status,
        meta: json!({"exit": 0}),
        started_at: OffsetDateTime::UNIX_EPOCH,
        finished_at: Some(OffsetDateTime::UNIX_EPOCH + Duration::DAY),
    }
}

#[tokio::test]
async fn the_ui_gets_the_messages_with_every_kind_of_block() {
    let mut get_session_history = MockGetSessionHistoryUseCase::default();
    get_session_history
        .expect_execute()
        .withf(|request| request.session_id == SESSION)
        .times(1)
        .returning(|_| {
            Ok(GetSessionHistoryUseCaseResponse {
                messages: vec![message(Role::Assistant, blocks())],
                ..history()
            })
        });
    let app = app_with(get_session_history);

    let response = get_session_history_command(app.state(), request(&SESSION.to_string()))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response).unwrap(),
        json!({
            "messages": [{
                "id": OTHER,
                "sessionId": SESSION,
                "role": "assistant",
                "blocks": [
                    {"type": "text", "text": "Hi"},
                    {"type": "thinking", "text": "Hm", "durationMs": 20},
                    {"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "ls"}},
                    {"type": "tool_result", "toolUseId": "t1", "content": "a.rs", "isError": false, "attachments": []},
                    {"type": "attachment", "attachment": {
                        "id": OTHER,
                        "name": "logo.png",
                        "kind": "image",
                        "mediaType": "image/png",
                        "size": 9,
                    }},
                ],
                "model": "anthropic/claude-opus-5-5",
                "createdAt": "1970-01-01T00:00:00Z",
            }],
            "toolCalls": [],
            "pending": [],
        })
    );
}

#[tokio::test]
async fn the_ui_gets_each_tool_call_in_its_status() {
    for (status, expected) in [
        (ToolCallStatus::Pending, "pending"),
        (ToolCallStatus::AwaitingPermission, "awaiting_permission"),
        (ToolCallStatus::Running, "running"),
        (ToolCallStatus::Done, "done"),
        (ToolCallStatus::Error, "error"),
        (ToolCallStatus::Denied, "denied"),
    ] {
        let mut get_session_history = MockGetSessionHistoryUseCase::default();
        get_session_history.expect_execute().times(1).returning(move |_| {
            Ok(GetSessionHistoryUseCaseResponse {
                tool_calls: vec![tool_call(status)],
                ..history()
            })
        });
        let app = app_with(get_session_history);

        let response = get_session_history_command(app.state(), request(&SESSION.to_string()))
            .await
            .unwrap();

        assert_eq!(
            to_value(&response.tool_calls).unwrap(),
            json!([{
                "id": OTHER,
                "sessionId": SESSION,
                "toolUseId": "t1",
                "name": "bash",
                "kind": "bash",
                "input": {"command": "ls"},
                "output": "a.rs",
                "status": expected,
                "meta": {"exit": 0},
                "startedAt": "1970-01-01T00:00:00Z",
                "finishedAt": "1970-01-02T00:00:00Z",
            }])
        );
    }
}

#[tokio::test]
async fn the_ui_gets_what_waits_for_permission() {
    let mut get_session_history = MockGetSessionHistoryUseCase::default();
    get_session_history.expect_execute().times(1).returning(|_| {
        let pending = PermissionRequest {
            id: PermissionRequestId(OTHER),
            session_id: SESSION,
            subagent: None,
            tool_call_id: ToolCallId(Uuid::from_u128(3)),
            tool: "bash".into(),
            kind: ToolKind::Bash,
            summary: "Run ls".into(),
            input: json!({"command": "ls"}),
            rule_pattern: Some("ls *".into()),
        };
        Ok(GetSessionHistoryUseCaseResponse {
            pending: vec![pending],
            ..history()
        })
    });
    let app = app_with(get_session_history);

    let response = get_session_history_command(app.state(), request(&SESSION.to_string()))
        .await
        .unwrap();

    assert_eq!(
        to_value(&response.pending).unwrap(),
        json!([{
            "id": OTHER,
            "sessionId": SESSION,
            "subagent": null,
            "toolCallId": ToolCallId(Uuid::from_u128(3)),
            "tool": "bash",
            "kind": "bash",
            "summary": "Run ls",
            "input": {"command": "ls"},
            "rulePattern": "ls *",
        }])
    );
}

#[tokio::test]
async fn an_id_that_is_not_one_is_refused() {
    let app = app_with(MockGetSessionHistoryUseCase::default());

    let error = get_session_history_command(app.state(), request("nope"))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::InvalidInput, "invalid session id `nope`")
    );
}

#[tokio::test]
async fn a_failure_reaches_the_ui_with_its_kind_and_message() {
    let mut get_session_history = MockGetSessionHistoryUseCase::default();
    get_session_history
        .expect_execute()
        .times(1)
        .returning(|_| Err(DomainError::new(ErrorKind::NotFound, "session not found")));
    let app = app_with(get_session_history);

    let error = get_session_history_command(app.state(), request(&SESSION.to_string()))
        .await
        .unwrap_err();

    assert_eq!(
        (error.kind, error.message.as_str()),
        (IpcErrorKind::NotFound, "session not found")
    );
}
