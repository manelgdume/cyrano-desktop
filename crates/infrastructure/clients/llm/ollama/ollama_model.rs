use super::ollama_wire::ModelDetails;
use cyrano_domain::value_objects::Effort;
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};

/// What the app needs to know about one model.
pub(super) struct OllamaModel {
    /// The window requests run in.
    pub(super) window: u64,
    pub(super) generates_text: bool,
    pub(super) thinks: bool,
    /// `None` when the server lists no capabilities.
    pub(super) sees: Option<bool>,
}

impl OllamaModel {
    /// For a model the server says nothing about.
    pub(super) const UNKNOWN: Self = Self {
        window: Self::FALLBACK_WINDOW,
        generates_text: true,
        thinks: false,
        sees: None,
    };

    /// The largest window asked for: the memory a bigger one takes grows with it, and a
    /// local model rarely holds up past it.
    const MAX_WINDOW: u64 = 32_768;
    /// When `/api/show` names no window.
    const FALLBACK_WINDOW: u64 = 8_192;

    /// The model's own window, capped at [`Self::MAX_WINDOW`], but never below the one the
    /// server already serves (`OLLAMA_CONTEXT_LENGTH`).
    pub(super) fn read(show: &Value) -> OllamaModel {
        let details: ModelDetails = Lenient::read(show);
        let trained = details
            .model_info
            .iter()
            .filter(|(key, _)| key.ends_with(".context_length"))
            .filter_map(|(_, length)| length.as_u64())
            .max();
        let window = trained
            .map_or(Self::FALLBACK_WINDOW, |length| length.min(Self::MAX_WINDOW))
            .max(*details.serving_context_length);
        let capabilities: Vec<&str> = details
            .capabilities
            .iter()
            .flatten()
            .map(String::as_str)
            .collect();
        OllamaModel {
            window,
            // Older servers list no capabilities.
            generates_text: capabilities.is_empty() || capabilities.contains(&"completion"),
            thinks: capabilities.contains(&"thinking"),
            sees: (!capabilities.is_empty()).then(|| capabilities.contains(&"vision")),
        }
    }

    /// The `think` field: GPT-OSS takes a level, other thinking models on or off.
    pub(super) fn think(model: &str, effort: Effort) -> Value {
        if model.contains("gpt-oss") {
            json!(match effort {
                Effort::Off | Effort::Minimal | Effort::Low => "low",
                Effort::Medium => "medium",
                _ => "high",
            })
        } else {
            json!(effort != Effort::Off)
        }
    }
}

#[cfg(test)]
#[path = "ollama_model_tests.rs"]
mod tests;
