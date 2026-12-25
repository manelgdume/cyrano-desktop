use super::*;
use crate::clients::llm::shared::TestConversation;
use serde_json::{json, Value};

fn sent(history: &[Message], files: &PromptAttachments) -> Value {
    let history = AnthropicMessages::history(history, files).unwrap();
    serde_json::to_value(history).unwrap()
}

#[test]
fn files_go_as_content_blocks() {
    let (message, files) = TestConversation::prompt_with_files();

    let content = sent(&[message], &files)[0]["content"].clone();

    assert_eq!(content[1]["type"], "image");
    assert_eq!(
        content[1]["source"],
        json!({"type": "base64", "media_type": "image/png", "data": "AQID"})
    );
    assert_eq!(content[3]["type"], "document");
    assert_eq!(content[3]["title"], "b.pdf");
    assert_eq!(content[3]["source"]["media_type"], "application/pdf");
    // It takes no videos: a note goes instead.
    assert_eq!(content[5]["type"], "text");
    assert_eq!(content[6]["text"], "look");
}

/// Thinking from another provider cannot be replayed; the tool call can.
#[test]
fn the_turn_of_another_provider_is_rebuilt_without_its_thinking() {
    let thinking = Block::Thinking {
        text: "secret".into(),
        duration_ms: None,
    };
    let call = Block::ToolUse {
        id: "t1".into(),
        name: "read_file".into(),
        input: json!({"path": "a"}),
    };
    let result = Block::ToolResult {
        tool_use_id: "t1".into(),
        content: "x".into(),
        is_error: false,
        attachments: vec![],
    };
    let history = [
        TestConversation::message(Role::User, vec![TestConversation::text("hi")]),
        TestConversation::reply_of("openai", "{}".into(), vec![thinking, call]),
        TestConversation::message(Role::User, vec![result]),
    ];

    let sent = sent(&history, &Default::default());

    assert_eq!(sent[1]["role"], "assistant");
    assert_eq!(sent[1]["content"].as_array().unwrap().len(), 1);
    assert_eq!(sent[1]["content"][0]["type"], "tool_use");
    assert_eq!(sent[2]["content"][0]["type"], "tool_result");
}
