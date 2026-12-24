use super::anthropic::AnthropicClient;
use super::gemini::GeminiClient;
use super::ollama::OllamaClient;
use super::openai::{OpenAiChatClient, OpenAiResponsesClient};
use super::shared::LlmClient;
use cyrano_domain::entities::ProviderConfig;
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::value_objects::ProviderKind;

/// Creates the client that speaks a provider's API.
#[derive(Default)]
pub struct LlmClientFactory;

impl LlmClientFactory {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, config: &ProviderConfig) -> ProviderResult<Box<dyn LlmClient>> {
        let ProviderConfig {
            id, label, family, ..
        } = config;
        Ok(match config.kind {
            ProviderKind::Anthropic => Box::new(AnthropicClient::new(
                Self::required_key(config)?,
                config.base_url.as_deref(),
            )?),
            ProviderKind::Gemini => Box::new(GeminiClient::new(
                label,
                Self::base_url(config)?,
                Self::required_key(config)?,
            )?),
            ProviderKind::OpenAiResponses => Box::new(OpenAiResponsesClient::new(
                id,
                label,
                *family,
                Self::base_url(config)?,
                Self::required_key(config)?,
            )?),
            ProviderKind::OpenAiCompatible => Box::new(
                OpenAiChatClient::new(
                    id,
                    label,
                    *family,
                    Self::base_url(config)?,
                    Self::key(config).map(str::to_string),
                )?
                .with_local(config.local),
            ),
            ProviderKind::Ollama => Box::new(OllamaClient::new(id, label, Self::base_url(config)?)?),
        })
    }

    fn key(config: &ProviderConfig) -> Option<&str> {
        config.api_key.as_deref().filter(|key| !key.is_empty())
    }

    fn required_key(config: &ProviderConfig) -> ProviderResult<&str> {
        Self::key(config)
            .ok_or_else(|| ProviderError::request_failed(format!("no API key for {}", config.label)))
    }

    fn base_url(config: &ProviderConfig) -> ProviderResult<&str> {
        config
            .base_url
            .as_deref()
            .ok_or_else(|| ProviderError::request_failed(format!("{} has no base URL", config.label)))
    }
}

#[cfg(test)]
#[path = "llm_client_factory_tests.rs"]
mod tests;
