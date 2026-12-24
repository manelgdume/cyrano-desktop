//! Google Gemini (`streamGenerateContent` over SSE).
//!
//! - Thinking depth follows the session's effort: `thinkingLevel` on Gemini 3 and later,
//!   `thinkingBudget` on 2.x. When a model rejects the level, retries one step lower, then
//!   with the model's default.
//! - Thought signatures must come back unchanged, so each turn keeps its streamed parts in
//!   `ProviderState`. Only adjacent unsigned text parts are joined; a signed part is never
//!   merged with another.
//! - Function calls keep the `id` Gemini 3 returns, and the matching `functionResponse`
//!   echoes it.

use super::gemini_messages::GeminiMessages;
use super::gemini_reply::GeminiReply;
use super::gemini_thinking::GeminiThinking;
use super::gemini_wire::{ListedModel, ModelPage};
use crate::clients::llm::shared::{Auth, HttpApi, LlmClient, TextModels};
use async_trait::async_trait;
use cyrano_domain::entities::{LlmRequest, LlmTurn, ModelInfo, ProviderSpec};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::ModelRef;
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::time::Duration;

pub(crate) struct GeminiClient {
    api: HttpApi,
}

impl GeminiClient {
    /// Whose models these are, and whose saved replies can go back as they came.
    pub(super) const PROVIDER_ID: &str = ProviderSpec::GOOGLE;

    pub(crate) fn new(label: &str, base_url: &str, api_key: &str) -> ProviderResult<Self> {
        Ok(Self {
            api: HttpApi::new(label, base_url, Auth::Header("x-goog-api-key", api_key.into()))?,
        })
    }

    /// `None` for a listed model an agent can't chat with.
    fn model_info(entry: &Value) -> Option<ModelInfo> {
        let model: ListedModel = Lenient::read(entry);
        let id = model.name.as_deref()?.trim_start_matches("models/");
        let chats = model
            .supported_generation_methods
            .iter()
            .any(|method| method == "generateContent");
        if !chats || !id.starts_with("gemini") || !TextModels::includes(id, entry) {
            return None;
        }
        Some(ModelInfo {
            model: ModelRef::new(Self::PROVIDER_ID, id),
            label: model.display_name.as_deref().unwrap_or(id).to_string(),
            context_window: model.input_token_limit.unwrap_or(1_000_000),
            local: false,
            options: Default::default(),
            inputs: None,
        })
    }

    fn body(request: &LlmRequest, thinking: GeminiThinking) -> Value {
        let mut body = json!({
            "systemInstruction": {"parts": [{"text": request.system}]},
            "contents": GeminiMessages::contents(&request.messages, &request.attachments),
            "generationConfig": {
                "maxOutputTokens": request.max_tokens.min(65_536),
            }
        });
        if thinking != GeminiThinking::Off {
            body["generationConfig"]["thinkingConfig"] = thinking.config();
        }
        if !request.tools.is_empty() {
            body["tools"] = json!([{"functionDeclarations": request.tools.iter().map(|tool| json!({
                "name": tool.name, "description": tool.description, "parametersJsonSchema": tool.input_schema
            })).collect::<Vec<_>>()}]);
        }
        body
    }

    /// Starts the reply, stepping the thinking back while the model rejects it.
    async fn start_reply(&self, request: &LlmRequest) -> ProviderResult<reqwest::Response> {
        let model = &request.model.model_id;
        let path = format!("/models/{model}:streamGenerateContent?alt=sse");
        let mut thinking = GeminiThinking::for_model(model, request.effort);
        loop {
            let error = match self.api.post_stream(&path, &Self::body(request, thinking)).await {
                Ok(response) => return Ok(response),
                Err(error) => error,
            };
            let about_thinking = error.contains("HTTP 400") && error.to_ascii_lowercase().contains("think");
            thinking = thinking
                .relax()
                .filter(|_| about_thinking)
                .ok_or_else(|| ProviderError::request_failed(error))?;
        }
    }
}

#[async_trait]
impl LlmClient for GeminiClient {
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        let mut models = Vec::new();
        let mut page_token = String::new();
        loop {
            let mut query = vec![("pageSize", "1000")];
            if !page_token.is_empty() {
                query.push(("pageToken", &page_token));
            }
            let reply = self
                .api
                .get_json("/models", &query, Duration::from_secs(20))
                .await?;
            let page: ModelPage = Lenient::read(&reply);
            models.extend(page.models.iter().filter_map(Self::model_info));
            page_token = page.next_page_token.0;
            if page_token.is_empty() {
                return Ok(models);
            }
        }
    }

    async fn stream(&self, request: LlmRequest, on_event: LlmEventFn<'_>) -> ProviderResult<LlmTurn> {
        let response = self.start_reply(&request).await?;
        let mut reply = GeminiReply::new(on_event);
        self.api
            .for_each_event(response, |event| {
                self.api.check_event(&event)?;
                reply.read(Lenient::read(&event));
                Ok(())
            })
            .await?;
        Ok(reply.finish())
    }
}
