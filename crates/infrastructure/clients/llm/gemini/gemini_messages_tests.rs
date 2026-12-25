use super::*;
use crate::clients::llm::shared::TestConversation;

fn call(id: &str, name: &str, input: Value) -> Block {
    Block::ToolUse {
        id: id.into(),
        name: name.into(),
        input,
    }
}

#[test]
fn files_go_as_inline_data() {
    let (message, files) = TestConversation::prompt_with_files();

    let parts = GeminiMessages::contents(&[message], &files)[0]["parts"].clone();

    assert_eq!(
        parts[1],
        json!({"inlineData": {"mimeType": "image/png", "data": "AQID"}})
    );
    assert_eq!(parts[3]["inlineData"]["mimeType"], "application/pdf");
    assert_eq!(parts[5]["inlineData"]["mimeType"], "video/mp4");
    assert_eq!(parts[6], json!({"text": "look"}));
}

#[test]
fn a_function_response_has_the_function_name_and_never_a_made_up_id() {
    let result = Block::ToolResult {
        tool_use_id: "g1".into(),
        content: "hit".into(),
        is_error: false,
        attachments: vec![],
    };
    let history = [
        TestConversation::message(Role::Assistant, vec![call("g1", "grep", json!({"pattern": "x"}))]),
        TestConversation::message(Role::User, vec![result]),
    ];

    let contents = GeminiMessages::contents(&history, &Default::default());

    assert_eq!(contents[0]["role"], "model");
    let response = &contents[1]["parts"][0]["functionResponse"];
    assert_eq!(response["name"], "grep");
    assert!(response.get("id").is_none(), "{response}");
}

#[test]
fn replays_signed_parts_and_echoes_gemini_call_ids() {
    let parts = json!([
        {"functionCall": {"id": "fc_1", "name": "grep", "args": {}}, "thoughtSignature": "sig"},
        {"functionCall": {"id": "fc_2", "name": "ls", "args": {}}}
    ]);
    let result = |id: &str, content: &str, is_error| Block::ToolResult {
        tool_use_id: id.into(),
        content: content.into(),
        is_error,
        attachments: vec![],
    };
    let calls = vec![call("fc_1", "grep", json!({})), call("fc_2", "ls", json!({}))];
    let history = [
        TestConversation::reply_of(GeminiClient::PROVIDER_ID, parts.to_string(), calls),
        TestConversation::message(
            Role::User,
            vec![result("fc_1", "a", false), result("fc_2", "b", true)],
        ),
    ];

    let contents = GeminiMessages::contents(&history, &Default::default());

    assert_eq!(contents[0]["parts"], parts);
    let response = |index: usize| &contents[1]["parts"][index]["functionResponse"];
    assert_eq!(response(0)["id"], "fc_1");
    assert_eq!(response(1)["name"], "ls");
    assert_eq!(response(1)["response"]["error"], "b");
}
