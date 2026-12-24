use super::*;
use crate::clients::llm::shared::TestConversation;
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::value_objects::{Effort, Role};

const PROVIDER_ID: &str = ProviderSpec::OPENAI;

const EVERYTHING: OpenAiReasoning = OpenAiReasoning {
    effort: Some("max"),
    summary: true,
    priority: true,
    compact_at: Some(200_000),
};

fn body() -> Value {
    let request = LlmRequest {
        model: ModelRef::new(PROVIDER_ID, "gpt-6-luna"),
        system: "sys".into(),
        messages: vec![TestConversation::message(
            Role::User,
            vec![TestConversation::text("hi")],
        )],
        attachments: Default::default(),
        tools: vec![ToolSpec {
            name: "read_file".into(),
            description: "Read a file".into(),
            input_schema: json!({"type": "object"}),
        }],
        max_tokens: 64_000,
        effort: Effort::Max,
        fast: true,
        compact_at: Some(200_000),
    };
    OpenAiResponsesClient::body(PROVIDER_ID, &request, EVERYTHING)
}

#[test]
fn a_request_has_flat_function_tools() {
    let tool = body()["tools"][0].clone();

    assert_eq!(tool["type"], "function");
    assert_eq!(tool["name"], "read_file");
    assert!(tool.get("function").is_none(), "{tool}");
}

#[test]
fn a_request_keeps_nothing_on_the_server_and_asks_for_its_reasoning() {
    let body = body();

    assert_eq!(body["instructions"], "sys");
    assert_eq!(body["store"], false);
    assert_eq!(body["reasoning"]["effort"], "max");
    assert_eq!(body["reasoning"]["summary"], "auto");
    assert_eq!(body["include"][0], "reasoning.encrypted_content");
    assert!(body.get("reasoning_effort").is_none(), "{body}");
}

#[test]
fn a_request_can_be_fast_and_compact_itself() {
    let body = body();

    assert_eq!(body["service_tier"], "priority");
    assert_eq!(
        body["context_management"][0],
        json!({"type": "compaction", "compact_threshold": 200_000})
    );
}
