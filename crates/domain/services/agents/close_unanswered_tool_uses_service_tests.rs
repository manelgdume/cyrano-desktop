use super::*;
use crate::entities::{MessageId, SessionId};
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

fn message(number: u128, role: Role, blocks: Vec<Block>) -> Message {
    Message {
        id: MessageId(Uuid::from_u128(number)),
        session_id: SessionId(Uuid::nil()),
        role,
        blocks,
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn call(id: &str) -> Block {
    Block::ToolUse {
        id: id.into(),
        name: "run_bash".into(),
        input: json!({}),
    }
}

fn result(id: &str) -> Block {
    Block::ToolResult {
        tool_use_id: id.into(),
        content: "ok".into(),
        is_error: false,
        attachments: vec![],
    }
}

fn close(history: Vec<Message>) -> Vec<Message> {
    CloseUnansweredToolUsesService::new()
        .execute(CloseUnansweredToolUsesServiceRequest { history })
        .history
}

/// The tool uses a message answers with an error.
fn failed_calls(message: &Message) -> Vec<&str> {
    message
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::ToolResult {
                tool_use_id,
                is_error: true,
                ..
            } => Some(tool_use_id.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn calls_cut_short_get_an_error_result_right_after_them() {
    let text = |text: &str| Block::Text { text: text.into() };
    let history = vec![
        message(1, Role::User, vec![text("fix it")]),
        message(2, Role::Assistant, vec![call("a"), call("b")]),
        // The app closed while `b` waited for permission; `a` had run.
        message(3, Role::User, vec![result("a")]),
        message(4, Role::Assistant, vec![call("c")]),
        message(5, Role::User, vec![text("are you there?")]),
    ];

    let closed = close(history);

    let shape: Vec<_> = closed
        .iter()
        .map(|message| (message.role, failed_calls(message)))
        .collect();

    assert_eq!(
        shape,
        vec![
            (Role::User, vec![]),
            (Role::Assistant, vec![]),
            (Role::User, vec!["b"]),
            (Role::User, vec![]),
            (Role::Assistant, vec![]),
            (Role::User, vec!["c"]),
            (Role::User, vec![]),
        ]
    );
}

#[test]
fn a_complete_conversation_stays_as_it_is() {
    let history = vec![
        message(1, Role::Assistant, vec![call("a")]),
        message(2, Role::User, vec![result("a")]),
    ];

    assert_eq!(close(history.clone()), history);
}
