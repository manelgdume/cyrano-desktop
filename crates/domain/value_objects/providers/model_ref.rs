use crate::exceptions::ProviderError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A model of a provider, as picked in the composer: `anthropic/claude-opus-5-5`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ModelRef {
    /// Provider id: `anthropic`, `openai`, `google`, `openrouter`, `ollama`, `lmstudio`
    /// or `custom-<uuid>`.
    pub provider: String,
    pub model_id: String,
}

impl ModelRef {
    pub fn new(provider: impl Into<String>, model_id: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            model_id: model_id.into(),
        }
    }

    /// `provider/model`. The model part may itself contain `/` (OpenRouter, Ollama tags).
    pub fn key(&self) -> String {
        format!("{}/{}", self.provider, self.model_id)
    }

    pub fn parse(key: &str) -> Result<Self, ProviderError> {
        match key.split_once('/') {
            Some((provider, model_id)) if !provider.is_empty() && !model_id.is_empty() => {
                Ok(Self::new(provider, model_id))
            }
            _ => Err(ProviderError::InvalidValue {
                field: "model",
                reason: format!("expected `provider/model`, got `{key}`"),
            }),
        }
    }
}

impl fmt::Display for ModelRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.provider, self.model_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_key_roundtrip_keeps_slashes_in_the_model() {
        let model = ModelRef::parse("openrouter/anthropic/claude-opus-5-5").unwrap();

        assert_eq!(model.provider, "openrouter");
        assert_eq!(model.model_id, "anthropic/claude-opus-5-5");
        assert_eq!(model.key(), "openrouter/anthropic/claude-opus-5-5");
    }

    #[test]
    fn a_key_without_its_provider_is_refused() {
        assert!(matches!(
            ModelRef::parse("nope"),
            Err(ProviderError::InvalidValue { field: "model", .. })
        ));
    }
}
