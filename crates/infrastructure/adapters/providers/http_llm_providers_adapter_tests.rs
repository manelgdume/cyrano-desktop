use super::*;
use crate::clients::TestServer;
use cyrano_domain::entities::{LlmRequest, PromptAttachments};
use cyrano_domain::value_objects::{Block, Effort, LlmEvent, ModelFamily, ModelRef, ProviderKind};
use serde_json::json;
use std::sync::Mutex;

fn adapter() -> HttpLlmProvidersAdapter {
    HttpLlmProvidersAdapter::new(HttpLlmProvidersAdapterDeps {
        clients: Arc::new(LlmClientFactory::new()),
    })
}

fn config(base_url: &str) -> ProviderConfig {
    ProviderConfig {
        id: "acme".into(),
        label: "Acme".into(),
        kind: ProviderKind::OpenAiCompatible,
        family: ModelFamily::Open,
        base_url: Some(base_url.into()),
        api_key: None,
        local: true,
    }
}

#[tokio::test]
async fn lists_the_models_that_write_text() {
    let server = TestServer::start(|request| match request.path.as_str() {
        "/models" => (200, r#"{"data":[{"id":"qwen3"},{"id":"nomic-embed"}]}"#.into()),
        path => (404, path.into()),
    })
    .await;

    let models = ListLlmModels::execute(&adapter(), &config(&server.url))
        .await
        .unwrap();

    let names: Vec<&str> = models.iter().map(|model| model.model.model_id.as_str()).collect();
    assert_eq!(names, ["qwen3"]);
}

#[tokio::test]
async fn a_provider_that_turns_the_key_down_fails_its_test() {
    let server = TestServer::start(|_| (401, r#"{"error":{"message":"bad key"}}"#.into())).await;

    let error = TestLlmProvider::execute(&adapter(), &config(&server.url))
        .await
        .unwrap_err()
        .to_string();

    assert!(error.contains("Acme") && error.contains("bad key"), "{error}");
}

#[tokio::test]
async fn a_reply_streams_in_and_ends_as_a_turn() {
    let server = TestServer::start(|_| {
        let pieces = ["Hel", "lo"].map(|text| {
            let event = json!({"choices": [{"delta": {"content": text}}]});
            format!("data: {event}\n\n")
        });
        (200, format!("{}data: [DONE]\n\n", pieces.concat()))
    })
    .await;
    let written = Mutex::new(Vec::new());
    let on_event = |event: LlmEvent| {
        if let LlmEvent::TextDelta(text) = event {
            written.lock().unwrap().push(text);
        }
    };
    let request = LlmRequest {
        model: ModelRef::new("acme", "qwen3"),
        system: String::new(),
        messages: Vec::new(),
        attachments: PromptAttachments::default(),
        tools: Vec::new(),
        max_tokens: 1,
        effort: Effort::Off,
        fast: false,
        compact_at: None,
    };

    let turn = StreamLlmTurn::execute(
        &adapter(),
        StreamLlmTurnInput {
            config: &config(&server.url),
            request,
            on_event: &on_event,
        },
    )
    .await
    .unwrap();

    assert_eq!(*written.lock().unwrap(), ["Hel", "lo"]);
    assert_eq!(turn.blocks, [Block::Text { text: "Hello".into() }]);
}
