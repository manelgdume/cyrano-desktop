//! What Chat Completions says, as JSON.

use cyrano_domain::value_objects::{Cost, Usage};
use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::Value;

/// One event of a streamed chat completion.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ChatEvent {
    pub(super) model: Lenient<String>,
    pub(super) usage: Lenient<Option<ChatUsage>>,
    pub(super) choices: LenientList<Choice>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Choice {
    pub(super) delta: Lenient<Delta>,
    pub(super) finish_reason: Lenient<Option<String>>,
}

/// What an event adds to the reply. Servers name the thinking one way or the other.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Delta {
    pub(super) reasoning_content: Lenient<Option<String>>,
    pub(super) reasoning: Lenient<Option<String>>,
    pub(super) content: Lenient<String>,
    pub(super) tool_calls: LenientList<CallPiece>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct CallPiece {
    pub(super) index: Lenient<Option<u64>>,
    pub(super) id: Lenient<Option<String>>,
    pub(super) function: Lenient<FunctionPiece>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct FunctionPiece {
    pub(super) name: Lenient<Option<String>>,
    pub(super) arguments: Lenient<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ChatUsage {
    pub(super) prompt_tokens: Lenient<u64>,
    pub(super) completion_tokens: Lenient<u64>,
    pub(super) prompt_tokens_details: Lenient<PromptTokensDetails>,
    /// DeepSeek's name for the cached tokens.
    pub(super) prompt_cache_hit_tokens: Lenient<u64>,
    /// What OpenRouter charged, in US dollars.
    pub(super) cost: Lenient<Option<f64>>,
    /// OpenRouter used the user's own key of the provider, which bills the call apart.
    pub(super) is_byok: Lenient<bool>,
    pub(super) cost_details: Lenient<CostDetails>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct CostDetails {
    pub(super) upstream_inference_cost: Lenient<Option<f64>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct PromptTokensDetails {
    pub(super) cached_tokens: Lenient<u64>,
    pub(super) cache_write_tokens: Lenient<u64>,
}

impl From<&ChatUsage> for Usage {
    fn from(usage: &ChatUsage) -> Self {
        let details = &usage.prompt_tokens_details;
        Self::from_prompt(
            *usage.prompt_tokens,
            (*details.cached_tokens).max(*usage.prompt_cache_hit_tokens),
            *details.cache_write_tokens,
            *usage.completion_tokens,
        )
    }
}

impl ChatUsage {
    /// What the call cost, when the server says it. With the user's own key OpenRouter only
    /// charges its fee, and the rest is what the provider bills.
    pub(super) fn reported_cost(&self) -> Option<Cost> {
        let charged = Cost::from_dollars((*self.cost)?)?;
        if !*self.is_byok {
            return Some(charged);
        }
        let upstream = Cost::from_dollars((*self.cost_details.upstream_inference_cost)?)?;
        Some(charged + upstream)
    }
}

/// The reply of `GET /models`.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ModelList {
    pub(super) data: LenientList<Value>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ListedModel {
    pub(super) id: Lenient<Option<String>>,
    pub(super) name: Lenient<Option<String>>,
    /// OpenRouter's name for the context window.
    pub(super) context_length: Lenient<Option<u64>>,
    pub(super) context_window: Lenient<Option<u64>>,
}
