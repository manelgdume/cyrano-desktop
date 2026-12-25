use super::*;
use crate::clients::llm::shared::TestConversation;

#[test]
fn pictures_go_beside_the_text() {
    let (message, files) = TestConversation::prompt_with_files();

    let sent = OllamaMessages::chat("sys", &[message], &files)[1].clone();

    assert_eq!(sent["images"], json!(["AQID"]));
    assert!(sent["content"].as_str().unwrap().ends_with("look"), "{sent}");
}

#[test]
fn a_call_goes_with_its_thinking_and_its_arguments_as_an_object() {
    let thinking = Block::Thinking {
        text: "plan".into(),
        duration_ms: None,
    };
    let call = Block::ToolUse {
        id: "c1".into(),
        name: "read_file".into(),
        input: json!({"path": "a"}),
    };
    let history = [TestConversation::message(Role::Assistant, vec![thinking, call])];

    let sent = OllamaMessages::chat("sys", &history, &Default::default());

    assert_eq!(sent[0], json!({"role": "system", "content": "sys"}));
    assert_eq!(sent[1]["thinking"], "plan");
    assert_eq!(
        sent[1]["tool_calls"][0]["function"]["arguments"],
        json!({"path": "a"})
    );
}

#[test]
fn a_tool_result_names_its_tool() {
    let call = Block::ToolUse {
        id: "c1".into(),
        name: "read_file".into(),
        input: json!({"path": "a"}),
    };
    let result = Block::ToolResult {
        tool_use_id: "c1".into(),
        content: "text".into(),
        is_error: false,
        attachments: vec![],
    };
    let history = [
        TestConversation::message(Role::User, vec![TestConversation::text("hi")]),
        TestConversation::message(Role::Assistant, vec![call]),
        TestConversation::message(Role::User, vec![result]),
    ];

    let sent = OllamaMessages::chat("sys", &history, &Default::default());

    assert_eq!(
        sent[3],
        json!({"role": "tool", "tool_name": "read_file", "content": "text"})
    );
}
