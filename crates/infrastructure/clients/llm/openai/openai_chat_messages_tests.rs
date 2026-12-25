use super::*;
use crate::clients::llm::shared::TestConversation;

/// The history as it is sent, after the system prompt.
fn sent(history: &[Message], files: &PromptAttachments, with_reasoning: bool) -> Vec<Value> {
    let mut messages = OpenAiChatMessages::chat("sys", history, files, with_reasoning);
    assert_eq!(messages.remove(0)["role"], "system");
    messages
}

#[test]
fn files_go_as_typed_parts() {
    let (message, files) = TestConversation::prompt_with_files();

    let content = sent(&[message], &files, false)[0]["content"].clone();

    assert_eq!(content[1]["image_url"]["url"], "data:image/png;base64,AQID");
    assert_eq!(
        content[3]["file"],
        json!({"filename": "b.pdf", "file_data": "data:application/pdf;base64,AQID"})
    );
    assert_eq!(content[5]["video_url"]["url"], "data:video/mp4;base64,AQID");
    assert_eq!(content[6], json!({"type": "text", "text": "look"}));
}

#[test]
fn plain_text_goes_as_a_string() {
    let history = [TestConversation::message(
        Role::User,
        vec![TestConversation::text("look")],
    )];

    assert_eq!(sent(&history, &Default::default(), false)[0]["content"], "look");
}

#[test]
fn calls_and_their_results_go_as_chat_messages() {
    let call = Block::ToolUse {
        id: "c1".into(),
        name: "read_file".into(),
        input: json!({"path": "a"}),
    };
    let result = Block::ToolResult {
        tool_use_id: "c1".into(),
        content: "body".into(),
        is_error: false,
        attachments: vec![],
    };
    let history = [
        TestConversation::message(Role::Assistant, vec![call]),
        TestConversation::message(Role::User, vec![result]),
    ];

    let sent = sent(&history, &Default::default(), false);

    assert_eq!(
        sent[0]["tool_calls"][0]["function"]["arguments"],
        "{\"path\":\"a\"}"
    );
    assert_eq!(sent[1]["role"], "tool");
    assert_eq!(sent[1]["tool_call_id"], "c1");
}

#[test]
fn reasoning_goes_back_only_to_who_wants_it() {
    let thinking = Block::Thinking {
        text: "look first".into(),
        duration_ms: None,
    };
    let history = [TestConversation::message(
        Role::Assistant,
        vec![thinking, TestConversation::text("ok")],
    )];

    let with = sent(&history, &Default::default(), true);
    let without = sent(&history, &Default::default(), false);

    assert_eq!(with[0]["reasoning_content"], "look first");
    assert!(without[0].get("reasoning_content").is_none());
}
