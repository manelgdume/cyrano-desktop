use cyrano_domain::value_objects::Effort;
use serde_json::{json, Value};

/// How deep the model thinks on one attempt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum GeminiThinking {
    /// Gemini 3 and later.
    Level(&'static str),
    /// Gemini 2.x: tokens, `-1` for dynamic.
    Budget(i32),
    /// The model's default.
    Default,
    /// No thinking config at all, for models that do not think.
    Off,
}

impl GeminiThinking {
    pub(super) fn for_model(model: &str, effort: Effort) -> Self {
        let id = model.trim_start_matches("models/");
        if id.starts_with("gemini-1") || id.starts_with("gemini-2") {
            // The docs' mapping of `reasoning_effort`; 0 turns thinking off.
            return Self::Budget(match effort {
                Effort::Off => 0,
                Effort::Minimal | Effort::Low => 1024,
                Effort::Medium => 8192,
                Effort::High => 24_576,
                Effort::XHigh | Effort::Max => -1,
            });
        }
        // Gemini 3 and later can't turn reasoning off; `minimal` is the floor.
        Self::Level(match effort {
            Effort::Off | Effort::Minimal => "MINIMAL",
            Effort::Low => "LOW",
            Effort::Medium => "MEDIUM",
            Effort::High => "HIGH",
            Effort::XHigh | Effort::Max => "XHIGH",
        })
    }

    /// One step back after a 400 about thinking.
    pub(super) fn relax(self) -> Option<Self> {
        match self {
            Self::Level("XHIGH") => Some(Self::Level("HIGH")),
            Self::Level(_) | Self::Budget(_) => Some(Self::Default),
            Self::Default => Some(Self::Off),
            Self::Off => None,
        }
    }

    pub(super) fn config(self) -> Value {
        let mut config = json!({"includeThoughts": true});
        match self {
            Self::Level(level) => config["thinkingLevel"] = json!(level),
            Self::Budget(tokens) => config["thinkingBudget"] = json!(tokens),
            Self::Default | Self::Off => {}
        }
        config
    }
}

#[cfg(test)]
#[path = "gemini_thinking_tests.rs"]
mod tests;
