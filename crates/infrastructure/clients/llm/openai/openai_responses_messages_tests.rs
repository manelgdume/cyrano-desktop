use super::*;
use crate::clients::llm::shared::TestConversation;
use cyrano_domain::entities::ProviderSpec;

const PROVIDER_ID: &str = ProviderSpec::OPENAI;

fn input(history: &[Message]) -> Vec<Value> {
    OpenAiResponsesMessages::input(PROVIDER_ID, history, &Default::default())
}

#[test]
fn files_go_as_input_parts() {
    let (message, files) = TestConversation::prompt_with_files();

    let content = OpenAiResponsesMessages::input(PROVIDER_ID, &[message], &files)[0]["content"].clone();

    assert_eq!(
        content[1],
        json!({"type": "input_image", "image_url": "data:image/png;base64,AQID"})
    );
    assert_eq!(
        content[3],
        json!({"type": "input_file", "filename": "b.pdf", "file_data": "data:application/pdf;base64,AQID"})
    );
    assert_eq!(content[5]["type"], "input_text");
    assert_eq!(content[6], json!({"type": "input_text", "text": "look"}));
}

#[test]
fn replays_its_own_items_as_they_came() {
    let own = json!([
        {"type": "reasoning", "id": "rs_1", "summary": [], "encrypted_content": "enc"},
        {"type": "function_call", "call_id": "c1", "name": "read_file", "arguments": "{}"}
    ]);
    let result = Block::ToolResult {
        tool_use_id: "c1".into(),
        content: "body".into(),
        is_error: false,
        attachments: vec![],
    };

    let input = input(&[
        TestConversation::message(Role::User, vec![TestConversation::text("hi")]),
        TestConversation::reply_of(PROVIDER_ID, own.to_string(), vec![]),
        TestConversation::message(Role::User, vec![result]),
    ]);

    assert_eq!(input[0]["role"], "user");
    assert_eq!(input[1]["encrypted_content"], "enc");
    assert_eq!(input[2]["call_id"], "c1");
    assert_eq!(input[3]["type"], "function_call_output");
    assert_eq!(input[3]["output"], "body");
}

#[test]
fn rebuilds_the_turn_of_another_provider() {
    let call = Block::ToolUse {
        id: "t9".into(),
        name: "grep".into(),
        input: json!({"pattern": "x"}),
    };

    let input = input(&[TestConversation::reply_of(
        "anthropic",
        "{}".into(),
        vec![TestConversation::text("done"), call],
    )]);

    assert_eq!(input[0]["role"], "assistant");
    assert_eq!(input[1]["type"], "function_call");
    assert_eq!(input[1]["arguments"], "{\"pattern\":\"x\"}");
}
