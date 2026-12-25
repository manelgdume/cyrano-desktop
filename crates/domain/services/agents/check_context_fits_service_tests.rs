use super::*;
use crate::entities::{MessageId, SessionId};
use crate::value_objects::{Effort, ModelRef, Role, Usage};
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

/// A text of this many tokens.
fn prompt(tokens: usize) -> Message {
    text(Role::User, &"word".repeat(tokens))
}

/// A short reply, after which the provider counted this many tokens in the conversation.
fn reply(tokens: u64) -> Message {
    Message {
        usage: Some(Usage::from_prompt(tokens, 0, 0, 0)),
        ..text(Role::Assistant, "ok")
    }
}

fn fits(system: &str, messages: Vec<Message>, window: u64) -> bool {
    let request = LlmRequest {
        model: ModelRef::new("xai", "grok-4.6"),
        system: system.into(),
        messages,
        attachments: PromptAttachments::default(),
        tools: vec![],
        max_tokens: 1,
        effort: Effort::High,
        fast: false,
        compact_at: None,
    };
    let request = CheckContextFitsServiceRequest {
        request: &request,
        window,
    };
    CheckContextFitsService::new().execute(request).fits
}

#[test]
fn it_keeps_room_for_a_reply_in_any_window() {
    for (window, tokens, expected) in [
        (1_000_000, 799_000, true),
        (1_000_000, 801_000, false),
        (128_000, 87_000, true),
        (128_000, 89_000, false),
        (9_000, 5_900, true),
        (9_000, 6_100, false),
    ] {
        assert_eq!(
            fits("", vec![prompt(tokens)], window),
            expected,
            "{tokens} in {window}"
        );
    }
}

/// The estimate is only for what came after it.
#[test]
fn what_the_provider_counted_wins() {
    let long = 200_000;
    for (counted, later, expected) in [
        (100_000, 10, true),
        (100_000, 70_000, false),
        (170_000, 10, false),
    ] {
        let messages = vec![prompt(long), reply(counted), prompt(later)];

        assert_eq!(fits("", messages, 200_000), expected, "{counted} and {later}");
    }
}

#[test]
fn a_short_conversation_fits_even_when_the_instructions_do_not_leave_room() {
    let system = "word".repeat(9_000);

    assert!(fits(&system, vec![prompt(100)], 8_000));
}
