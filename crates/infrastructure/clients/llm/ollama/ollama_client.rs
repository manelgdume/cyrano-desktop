//! Ollama's own chat API (`/api/chat`). Its OpenAI-compatible endpoint runs every model in
//! the server's default window (4,096 tokens) and quietly drops the start of longer
//! conversations; here each request sets `num_ctx` to the window the app plans with.

use super::ollama_messages::OllamaMessages;
use super::ollama_model::OllamaModel;
use super::ollama_reply::OllamaReply;
use super::ollama_wire::{ChatLine, ListedModel, Tags};
use crate::clients::llm::shared::{Auth, ChatTools, HttpApi, LlmClient, TextModels};
use async_trait::async_trait;
use cyrano_domain::entities::{LlmRequest, LlmTurn, ModelInfo};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{ModelInputs, ModelRef};
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::time::Duration;

pub(crate) struct OllamaClient {
    id: String,
    api: HttpApi,
}

impl OllamaClient {
    /// `base_url` is the server's OpenAI base (`http://localhost:11434/v1`) or its root.
    pub(crate) fn new(id: &str, label: &str, base_url: &str) -> ProviderResult<Self> {
        let root = base_url.trim_end_matches('/');
        let root = root.strip_suffix("/v1").unwrap_or(root);
        Ok(Self {
            id: id.into(),
            api: HttpApi::new(label, root, Auth::None)?,
        })
    }

    async fn show(&self, model: &str) -> ProviderResult<OllamaModel> {
        let details = self
            .api
            .post_json("/api/show", &json!({ "model": model }))
            .await?;
        Ok(OllamaModel::read(&details))
    }

    /// `None` for a model that writes no text.
    fn model_info(&self, name: String, shape: OllamaModel) -> Option<ModelInfo> {
        shape.generates_text.then(|| ModelInfo {
            model: ModelRef::new(&self.id, &name),
            label: name,
            context_window: shape.window,
            local: true,
            options: Default::default(),
            inputs: shape.sees.map(|images| ModelInputs {
                images,
                ..Default::default()
            }),
        })
    }

    fn body(request: &LlmRequest, shape: &OllamaModel) -> Value {
        let model = &request.model.model_id;
        let mut body = json!({
            "model": model,
            "stream": true,
            "messages": OllamaMessages::chat(&request.system, &request.messages, &request.attachments),
            "options": { "num_ctx": shape.window },
        });
        if shape.thinks {
            body["think"] = OllamaModel::think(model, request.effort);
        }
        if !request.tools.is_empty() {
            body["tools"] = ChatTools::definitions(&request.tools);
        }
        body
    }
}

#[async_trait]
impl LlmClient for OllamaClient {
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        let reply = self
            .api
            .get_json("/api/tags", &[], Duration::from_secs(3))
            .await?;
        let tags: Tags = Lenient::read(&reply);
        let names: Vec<String> = tags
            .models
            .iter()
            .filter_map(|entry| {
                let model: ListedModel = Lenient::read(entry);
                model.name.0.filter(|name| TextModels::includes(name, entry))
            })
            .collect();
        let shapes = futures::future::join_all(names.iter().map(|name| self.show(name))).await;
        let mut models: Vec<ModelInfo> = names
            .into_iter()
            .zip(shapes)
            .filter_map(|(name, shape)| self.model_info(name, shape.unwrap_or(OllamaModel::UNKNOWN)))
            .collect();
        models.sort_by(|left, right| left.model.model_id.cmp(&right.model.model_id));
        Ok(models)
    }

    async fn stream(&self, request: LlmRequest, on_event: LlmEventFn<'_>) -> ProviderResult<LlmTurn> {
        let shape = self.show(&request.model.model_id).await?;
        let response = self
            .api
            .post_stream("/api/chat", &Self::body(&request, &shape))
            .await
            .map_err(ProviderError::request_failed)?;
        let mut reply = OllamaReply::new(on_event);
        self.api
            .for_each_line(response, |line| {
                let line: ChatLine = Lenient::read(&line);
                if let Some(error) = &*line.error {
                    return Err(self.api.failure(error));
                }
                reply.read(line);
                Ok(())
            })
            .await?;
        Ok(reply.finish(request.model.model_id))
    }
}

#[cfg(test)]
#[path = "ollama_client_tests.rs"]
mod tests;
