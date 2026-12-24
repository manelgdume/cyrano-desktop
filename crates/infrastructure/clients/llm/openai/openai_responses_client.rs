//! OpenAI Responses API (`POST /v1/responses`), used for OpenAI and xAI.
//!
//! Chat Completions rejects function tools combined with reasoning on current OpenAI models,
//! so OpenAI goes through Responses; xAI documents Responses as its primary API and Chat
//! Completions as legacy. OpenRouter, DeepSeek and local servers keep Chat Completions
//! (see `openai_chat_client.rs`).
//!
//! - Stateless: `store: false`. Each turn's output items (reasoning with its
//!   `encrypted_content`, messages, function calls) are kept in `ProviderState` and replayed
//!   in order on the next request, so reasoning carries across tool calls.
//! - Streams reasoning summaries and text as they arrive.
//! - When the model rejects the requested reasoning effort or summaries, retries with a
//!   lower effort, then without them.

use super::input_modalities::InputModalities;
use super::openai_model::OpenAiModel;
use super::openai_reasoning::OpenAiReasoning;
use super::openai_responses_messages::OpenAiResponsesMessages;
use super::openai_responses_reply::OpenAiResponsesReply;
use super::openai_responses_wire::{ListedModel, ModelList};
use crate::clients::llm::shared::{Auth, HttpApi, LlmClient, TextModels};
use async_trait::async_trait;
use cyrano_domain::entities::{LlmRequest, LlmTurn, ModelInfo, ToolSpec};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::request::GetModelOptionsServiceRequest;
use cyrano_domain::services::GetModelOptionsService;
use cyrano_domain::value_objects::{ModelFamily, ModelRef};
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::time::Duration;

pub(crate) struct OpenAiResponsesClient {
    id: String,
    family: ModelFamily,
    api: HttpApi,
}

impl OpenAiResponsesClient {
    pub(crate) fn new(
        id: &str,
        label: &str,
        family: ModelFamily,
        base_url: &str,
        api_key: &str,
    ) -> ProviderResult<Self> {
        Ok(Self {
            id: id.into(),
            family,
            api: HttpApi::new(label, base_url, Auth::Bearer(api_key.into()))?,
        })
    }

    /// Whether a listed model chats: GPT, o-series and Codex on OpenAI; Grok text models on xAI.
    fn chats(&self, id: &str) -> bool {
        if self.family == ModelFamily::Grok {
            id.starts_with("grok") && !id.contains("imagine") && !id.contains("vision")
        } else {
            id.starts_with("gpt-") || id.starts_with('o') || id.contains("codex")
        }
    }

    /// `None` for a listed model an agent can't chat with.
    fn model_info(&self, entry: &Value) -> Option<ModelInfo> {
        let model: ListedModel = Lenient::read(entry);
        let id = model.id.0?;
        if !self.chats(&id) || !TextModels::includes(&id, entry) {
            return None;
        }
        Some(ModelInfo {
            model: ModelRef::new(&self.id, &id),
            // The Models API has no context window field.
            context_window: OpenAiModel::known_window(&id),
            label: OpenAiModel::name(&id),
            local: false,
            options: Default::default(),
            inputs: InputModalities::of(entry),
        })
    }

    /// Whether the model takes `reasoning.effort`. Grok models take it only where the docs
    /// list levels for them (4.3 and 4.5 onwards); the rest reason without a setting.
    fn takes_effort(&self, model: &ModelRef) -> bool {
        if self.family == ModelFamily::Grok {
            !GetModelOptionsService::new()
                .execute(GetModelOptionsServiceRequest { model })
                .options
                .efforts
                .is_empty()
        } else {
            OpenAiModel::is_reasoning(&model.model_id)
        }
    }

    fn body(provider: &str, request: &LlmRequest, reasoning: OpenAiReasoning) -> Value {
        let mut body = json!({
            "model": request.model.model_id,
            "instructions": request.system,
            "input": OpenAiResponsesMessages::input(provider, &request.messages, &request.attachments),
            "stream": true,
            "store": false,
            "max_output_tokens": request.max_tokens,
        });
        if !request.tools.is_empty() {
            body["tools"] = request.tools.iter().map(Self::tool).collect();
            body["parallel_tool_calls"] = json!(true);
        }
        if let Some(effort) = reasoning.effort {
            body["reasoning"] = json!({ "effort": effort });
            if reasoning.summary {
                body["reasoning"]["summary"] = json!("auto");
            }
            body["include"] = json!(["reasoning.encrypted_content"]);
        }
        if reasoning.priority {
            body["service_tier"] = json!("priority");
        }
        if let Some(threshold) = reasoning.compact_at {
            body["context_management"] = json!([{"type": "compaction", "compact_threshold": threshold}]);
        }
        body
    }

    fn tool(tool: &ToolSpec) -> Value {
        json!({
            "type": "function",
            "name": tool.name,
            "description": tool.description,
            "parameters": tool.input_schema,
            "strict": false,
        })
    }

    /// Starts the reply, dropping or lowering what the model rejects.
    async fn start_reply(&self, request: &LlmRequest) -> ProviderResult<reqwest::Response> {
        let mut reasoning = OpenAiReasoning {
            effort: self
                .takes_effort(&request.model)
                .then(|| OpenAiReasoning::effort_name(request.effort)),
            summary: true,
            priority: request.fast,
            compact_at: request.compact_at,
        };
        loop {
            let error = match self
                .api
                .post_stream("/responses", &Self::body(&self.id, request, reasoning))
                .await
            {
                Ok(response) => return Ok(response),
                Err(error) => error,
            };
            reasoning = reasoning
                .relax(&error)
                .filter(|_| error.contains("HTTP 400"))
                .ok_or_else(|| ProviderError::request_failed(error))?;
        }
    }
}

#[async_trait]
impl LlmClient for OpenAiResponsesClient {
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        let reply = self.api.get_json("/models", &[], Duration::from_secs(20)).await?;
        let list: ModelList = Lenient::read(&reply);
        let mut models: Vec<ModelInfo> = list
            .data
            .iter()
            .filter_map(|entry| self.model_info(entry))
            .collect();
        models.sort_by(|left, right| left.model.model_id.cmp(&right.model.model_id));
        Ok(models)
    }

    async fn stream(&self, request: LlmRequest, on_event: LlmEventFn<'_>) -> ProviderResult<LlmTurn> {
        let response = self.start_reply(&request).await?;
        let mut reply = OpenAiResponsesReply::new(&self.api, on_event);
        self.api
            .for_each_event(response, |event| reply.read(Lenient::read(&event)))
            .await?;
        reply.finish(&self.id)
    }
}

#[cfg(test)]
#[path = "openai_responses_client_tests.rs"]
mod tests;
