use super::*;
use crate::entities::{Message, MessageId, SessionId};
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

fn message(role: Role, block: Block) -> Message {
    Message {
        id: MessageId(Uuid::nil()),
        session_id: SessionId(Uuid::nil()),
        role,
        blocks: vec![block],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn text(role: Role, text: &str) -> Message {
    message(role, Block::Text { text: text.into() })
}

fn transcript(messages: &[Message], max_chars: usize) -> String {
    let request = WriteTranscriptServiceRequest { messages, max_chars };
    WriteTranscriptService::new().execute(request).transcript
}

#[test]
fn it_has_what_each_one_said_and_did() {
    let call = Block::ToolUse {
        id: "1".into(),
        name: "bash".into(),
        input: json!({"command": "make"}),
    };
    let result = Block::ToolResult {
        tool_use_id: "1".into(),
        content: "no rule".into(),
        is_error: true,
        attachments: vec![],
    };

    let transcript = transcript(
        &[
            text(Role::User, "Build it"),
            message(Role::Assistant, call),
            message(Role::User, result),
            text(Role::Assistant, "It has no rule."),
        ],
        1_000,
    );

    assert_eq!(
        transcript,
        "User: Build it\n\nAgent calls bash: {\"command\":\"make\"}\n\nError: no rule\n\nAgent: It has no rule."
    );
}

#[test]
fn the_middle_of_a_long_one_is_left_out() {
    let long = format!("ñ{}z", "-".repeat(100));

    let transcript = transcript(&[text(Role::User, &long)], 40);

    assert!(transcript.starts_with("User: ñ---\n["), "{transcript}");
    assert!(transcript.contains("[68 characters left out]"), "{transcript}");
    assert!(
        transcript.ends_with(&format!("{}z", "-".repeat(29))),
        "{transcript}"
    );
}
