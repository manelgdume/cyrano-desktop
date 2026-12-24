//! What Ollama says, as JSON.

use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

/// The reply of `/api/tags`.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Tags {
    pub(super) models: LenientList<Value>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ListedModel {
    pub(super) name: Lenient<Option<String>>,
}

/// The reply of `/api/show`.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ModelDetails {
    /// Its keys start with the model's architecture: `gemma3.context_length`.
    pub(super) model_info: Lenient<HashMap<String, Value>>,
    pub(super) serving_context_length: Lenient<u64>,
    pub(super) capabilities: LenientList<Option<String>>,
}

/// One line of a streamed `/api/chat` reply. The counts come with the last one.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ChatLine {
    pub(super) error: Lenient<Option<String>>,
    pub(super) message: Lenient<ChatMessage>,
    pub(super) done: Lenient<bool>,
    pub(super) done_reason: Lenient<Option<String>>,
    pub(super) prompt_eval_count: Lenient<u64>,
    pub(super) eval_count: Lenient<u64>,
    pub(super) prompt_eval_cached_count: Lenient<u64>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ChatMessage {
    pub(super) thinking: Lenient<String>,
    pub(super) content: Lenient<String>,
    pub(super) tool_calls: LenientList<ToolCall>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ToolCall {
    pub(super) id: Lenient<String>,
    pub(super) function: Lenient<FunctionCall>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct FunctionCall {
    pub(super) name: Lenient<String>,
    /// An object, but some models send it as a JSON string.
    pub(super) arguments: Value,
}
