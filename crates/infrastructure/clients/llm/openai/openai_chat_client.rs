//! OpenAI-compatible Chat Completions: DeepSeek, OpenRouter, Ollama, LM Studio, vLLM, custom
//! endpoints.
//!
//! OpenAI itself goes through the Responses API (`openai_responses_client.rs`): its Chat Completions
//! endpoint rejects function tools together with reasoning on current models.

use super::input_modalities::InputModalities;
use super::openai_chat_messages::OpenAiChatMessages;
use super::openai_chat_reply::OpenAiChatReply;
use super::openai_chat_wire::{ListedModel, ModelList};
use super::openai_model::OpenAiModel;
use crate::clients::llm::shared::{Auth, ChatTools, HttpApi, LlmClient, TextModels};
use async_trait::async_trait;
use cyrano_domain::entities::{LlmRequest, LlmTurn, ModelInfo};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::request::GetModelOptionsServiceRequest;
use cyrano_domain::services::GetModelOptionsService;
use cyrano_domain::value_objects::{Effort, ModelFamily, ModelRef};
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::time::Duration;

pub(crate) struct OpenAiChatClient {
    id: String,
    family: ModelFamily,
    local: bool,
    api: HttpApi,
}

impl OpenAiChatClient {
    pub(crate) fn new(
        id: &str,
        label: &str,
        family: ModelFamily,
        base_url: &str,
        api_key: Option<String>,
    ) -> ProviderResult<Self> {
        let auth = api_key.map_or(Auth::None, Auth::Bearer);
        let mut api = HttpApi::new(label, base_url, auth)?;
        if family == ModelFamily::Routed {
            api = api.with_header("X-Title", "Cyrano");
        }
        Ok(Self {
            id: id.into(),
            family,
            local: false,
            api,
        })
    }

    /// Marks the models as running on this machine.
    pub(crate) fn with_local(mut self, local: bool) -> Self {
        self.local = local;
        self
    }

    /// The value sent as `reasoning_effort`. DeepSeek: thinking on by default,
    /// `none`/`low`/`high`/`max` (api-docs.deepseek.com, thinking mode).
    fn effort_value(&self, effort: Effort) -> &'static str {
        match (self.family, effort) {
            (ModelFamily::DeepSeek, Effort::Off) => "none",
            _ => effort.as_str(),
        }
    }

    /// `None` for a listed model that writes no text.
    fn model_info(&self, entry: &Value) -> Option<ModelInfo> {
        let model: ListedModel = Lenient::read(entry);
        let id = model.id.0?;
        if !TextModels::includes(&id, entry) {
            return None;
        }
        Some(ModelInfo {
            model: ModelRef::new(&self.id, &id),
            label: model.name.0.unwrap_or_else(|| self.name_of(id)),
            context_window: model.context_length.or(*model.context_window).unwrap_or(128_000),
            local: self.local,
            options: Default::default(),
            inputs: InputModalities::of(entry),
        })
    }

    /// What to call a model that comes without a name. One of a local server or of a custom
    /// endpoint keeps the name it was given there.
    fn name_of(&self, id: String) -> String {
        if self.family == ModelFamily::DeepSeek {
            OpenAiModel::name(&id)
        } else {
            id
        }
    }

    fn body(&self, request: &LlmRequest) -> Value {
        let returns_reasoning = self.family == ModelFamily::DeepSeek;
        let mut body = json!({
            "model": request.model.model_id,
            "stream": true,
            "messages": OpenAiChatMessages::chat(&request.system, &request.messages, &request.attachments, returns_reasoning),
        });
        // Ollama and LM Studio report usage too: without it the context meter stays at 0%.
        body["stream_options"] = json!({"include_usage": true});
        if !self.local {
            body["max_tokens"] = json!(request.max_tokens.min(32_000));
        }
        if Self::takes_effort(&request.model) {
            body["reasoning_effort"] = json!(self.effort_value(request.effort));
        }
        if !request.tools.is_empty() {
            body["tools"] = ChatTools::definitions(&request.tools);
        }
        body
    }

    /// Only some models take an effort (DeepSeek, Ollama's GPT-OSS).
    fn takes_effort(model: &ModelRef) -> bool {
        !GetModelOptionsService::new()
            .execute(GetModelOptionsServiceRequest { model })
            .options
            .efforts
            .is_empty()
    }
}

#[async_trait]
impl LlmClient for OpenAiChatClient {
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        let timeout = Duration::from_secs(if self.local { 3 } else { 20 });
        let list: ModelList = Lenient::read(&self.api.get_json("/models", &[], timeout).await?);
        let mut models: Vec<ModelInfo> = list
            .data
            .iter()
            .filter_map(|entry| self.model_info(entry))
            .collect();
        models.sort_by(|left, right| left.model.model_id.cmp(&right.model.model_id));
        Ok(models)
    }

    async fn stream(&self, request: LlmRequest, on_event: LlmEventFn<'_>) -> ProviderResult<LlmTurn> {
        let response = self
            .api
            .post_stream("/chat/completions", &self.body(&request))
            .await
            .map_err(ProviderError::request_failed)?;
        let mut reply = OpenAiChatReply::new(on_event);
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

#[cfg(test)]
#[path = "openai_chat_client_tests.rs"]
mod tests;
