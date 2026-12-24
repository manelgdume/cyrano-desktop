use serde::{Deserialize, Serialize};

/// Whose models a provider serves: decides the options each model offers and the quirks of
/// its API, so nothing else has to look at the provider's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelFamily {
    /// Anthropic's Claude.
    Claude,
    /// OpenAI's GPT, o-series and Codex.
    Gpt,
    /// Google's Gemini.
    Gemini,
    /// xAI's Grok.
    Grok,
    /// DeepSeek: thinking on by default, and its reasoning must go back with tool calls.
    DeepSeek,
    /// A router to other providers' models (OpenRouter); reasoning settings are not sent.
    Routed,
    /// Anything else OpenAI-compatible: local servers and endpoints the user added.
    Open,
}
