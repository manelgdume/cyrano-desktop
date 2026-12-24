use anthropic::types::beta::messages::BetaEffortLevel;
use cyrano_domain::value_objects::Effort;

/// What a Claude model takes, told by its id.
pub(super) struct AnthropicModel<'a> {
    /// Without a trailing snapshot date (`claude-sonnet-4-20250514` → `claude-sonnet-4`).
    id: &'a str,
}

impl<'a> AnthropicModel<'a> {
    pub(super) fn new(name: &'a str) -> Self {
        let id = match name.rsplit_once('-') {
            Some((base, date)) if date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()) => base,
            _ => name,
        };
        Self { id }
    }

    /// Whether it takes `thinking: adaptive` and `output_config.effort`: Claude 4.6 and later.
    /// Claude 4.5 and earlier only have extended thinking and reject `adaptive`.
    pub(super) fn thinks_adaptively(&self) -> bool {
        let id = self.id;
        !(id.contains("-3-")
            || id.contains("-3.")
            || id.ends_with("-4")
            || id.contains("-4-0")
            || id.contains("-4-1")
            || id.contains("-4-5"))
    }

    /// Whether thinking can't be turned off: the least Sonnet 5.5 takes is `between_tools`.
    pub(super) fn always_thinks(&self) -> bool {
        self.id == "claude-sonnet-5-5"
    }

    /// Whether it has server-side refusal fallback. Claude Mythos 5 and Claude Haiku 5.5 have
    /// none: a request there that names fallbacks keeps the refusal or fails.
    pub(super) fn has_fallbacks(&self) -> bool {
        [
            "claude-fable-5-2",
            "claude-mythos-5-2",
            "claude-fable-5-1",
            "claude-mythos-5-1",
            "claude-fable-5",
            "claude-opus-5-5",
            "claude-opus-5",
            "claude-sonnet-5-5",
        ]
        .contains(&self.id)
    }

    /// `xhigh` exists on Claude 4.7 and later; Claude 4.6 and Mythos Preview stop at `max`
    /// without it. `Off` is not an effort level: the caller turns thinking off instead.
    pub(super) fn effort(&self, effort: Effort) -> BetaEffortLevel {
        let no_xhigh = self.id.contains("-4-6") || self.id.contains("mythos-preview");
        match effort {
            Effort::Off | Effort::Minimal | Effort::Low => BetaEffortLevel::Low,
            Effort::Medium => BetaEffortLevel::Medium,
            Effort::High => BetaEffortLevel::High,
            Effort::XHigh if no_xhigh => BetaEffortLevel::High,
            Effort::XHigh => BetaEffortLevel::XHigh,
            Effort::Max => BetaEffortLevel::Max,
        }
    }
}

#[cfg(test)]
#[path = "anthropic_model_tests.rs"]
mod tests;
