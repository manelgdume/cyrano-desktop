use anthropic::types::beta::messages::{
    BetaContentBlock, BetaIterationsUsageItem, BetaMessage, BetaRefusalCategory, BetaSpeed, BetaStopDetails,
    BetaStopReason, BetaUsage,
};
use cyrano_domain::entities::BilledCall;
use cyrano_domain::value_objects::Usage;

/// What Anthropic bills for a finished message. Its own usage only has the attempt that
/// answered: compacting the context and the models that declined before are in `iterations`.
pub(super) struct AnthropicBilling;

impl AnthropicBilling {
    /// What the attempt that answered used.
    pub(super) fn usage(usage: &BetaUsage) -> Usage {
        Self::tokens(
            usage.input_tokens,
            usage.output_tokens,
            usage.cache_read_input_tokens,
            usage.cache_creation_input_tokens,
        )
    }

    pub(super) fn calls(message: &BetaMessage) -> Vec<BilledCall> {
        let fast = message.usage.speed == Some(BetaSpeed::Fast);
        let mut declines = Self::declines(message).into_iter();
        let iterations = message.usage.iterations.as_deref().unwrap_or_default();
        if iterations.is_empty() {
            let usage = Self::usage(&message.usage);
            return Self::is_billed(&usage, declines.next().as_ref())
                .then(|| Self::call(message.model.to_string(), usage, fast))
                .into_iter()
                .collect();
        }
        iterations
            .iter()
            .filter_map(|iteration| {
                let usage = Self::tokens(
                    iteration.input_tokens().unwrap_or_default(),
                    iteration.output_tokens().unwrap_or_default(),
                    iteration.cache_read_input_tokens(),
                    iteration.cache_creation_input_tokens(),
                );
                let is_attempt = matches!(
                    iteration,
                    BetaIterationsUsageItem::Message(_) | BetaIterationsUsageItem::FallbackMessage(_)
                );
                let decline = is_attempt.then(|| declines.next()).flatten();
                let model = iteration
                    .model()
                    .map_or_else(|| message.model.to_string(), |model| model.to_string());
                Self::is_billed(&usage, decline.as_ref()).then(|| Self::call(model, usage, fast))
            })
            .collect()
    }

    fn call(model: String, usage: Usage, fast: bool) -> BilledCall {
        BilledCall {
            served_by: Some(model),
            usage,
            fast,
            reported_cost: None,
        }
    }

    /// Why each attempt declined, in order. The attempts that follow, if any, did not.
    fn declines(message: &BetaMessage) -> Vec<Option<BetaRefusalCategory>> {
        let mut declines: Vec<_> = message
            .content
            .iter()
            .filter_map(|block| match block {
                BetaContentBlock::Fallback(fallback) => Some(fallback.trigger.category.clone()),
                _ => None,
            })
            .collect();
        if message.stop_reason == Some(BetaStopReason::Refusal) {
            declines.push(match &message.stop_details {
                Some(BetaStopDetails::Refusal(details)) => details.category.clone(),
                _ => None,
            });
        }
        declines
    }

    /// A model that declines before it writes anything is only billed for some reasons.
    fn is_billed(usage: &Usage, decline: Option<&Option<BetaRefusalCategory>>) -> bool {
        match decline {
            Some(category) if usage.output_tokens == 0 => matches!(
                category,
                Some(
                    BetaRefusalCategory::Bio
                        | BetaRefusalCategory::FrontierLlm
                        | BetaRefusalCategory::ReasoningExtraction
                )
            ),
            _ => true,
        }
    }

    /// Anthropic counts what it reads and writes in the cache apart from the input.
    fn tokens(input: i64, output: i64, cache_read: Option<i64>, cache_write: Option<i64>) -> Usage {
        let count = |tokens: i64| tokens.max(0) as u64;
        Usage {
            input_tokens: count(input),
            output_tokens: count(output),
            cache_read_tokens: count(cache_read.unwrap_or(0)),
            cache_write_tokens: count(cache_write.unwrap_or(0)),
        }
    }
}

#[cfg(test)]
#[path = "anthropic_billing_tests.rs"]
mod tests;
