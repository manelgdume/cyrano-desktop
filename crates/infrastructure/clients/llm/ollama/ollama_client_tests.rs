use super::*;
use crate::clients::TestServer;
use cyrano_domain::entities::PromptAttachments;
use cyrano_domain::value_objects::Effort;

#[tokio::test]
async fn a_failure_names_the_provider_once() {
    let server = TestServer::start(|request| match request.path.as_str() {
        "/api/show" => (200, "{}".into()),
        _ => (500, r#"{"error":"out of memory"}"#.into()),
    })
    .await;
    let client = OllamaClient::new("ollama", "Ollama", &server.url).unwrap();
    let request = LlmRequest {
        model: ModelRef::new("ollama", "qwen3:8b"),
        system: String::new(),
        messages: Vec::new(),
        attachments: PromptAttachments::default(),
        tools: Vec::new(),
        max_tokens: 1,
        effort: Effort::Off,
        fast: false,
        compact_at: None,
    };

    let error = client.stream(request, &|_| {}).await.unwrap_err().to_string();

    assert!(error.contains("out of memory"), "{error}");
    assert_eq!(error.matches("Ollama").count(), 1, "{error}");
}
