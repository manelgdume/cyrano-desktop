use serde::{Deserialize, Serialize};
use std::fmt;

/// The wire protocol a provider speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Anthropic,
    /// OpenAI Chat Completions: OpenRouter, DeepSeek, LM Studio, vLLM…
    #[serde(rename = "openai_compatible")]
    OpenAiCompatible,
    /// OpenAI's Responses API: OpenAI and xAI.
    #[serde(rename = "openai_responses")]
    OpenAiResponses,
    Gemini,
    /// Ollama's own chat API, which, unlike its OpenAI one, takes the context window.
    Ollama,
}

impl ProviderKind {
    /// Every value, in declaration order.
    pub const ALL: [Self; 5] = [
        Self::Anthropic,
        Self::OpenAiCompatible,
        Self::OpenAiResponses,
        Self::Gemini,
        Self::Ollama,
    ];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAiCompatible => "openai_compatible",
            Self::OpenAiResponses => "openai_responses",
            Self::Gemini => "gemini",
            Self::Ollama => "ollama",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }
}

impl fmt::Display for ProviderKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
