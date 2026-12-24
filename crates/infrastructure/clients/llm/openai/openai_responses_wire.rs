//! What the Responses API says, as JSON.

use crate::clients::llm::shared::ToolInput;
use cyrano_domain::value_objects::{Block, Cost, Usage};
use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::Value;

/// One event of a streamed response: each kind fills some of the fields.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ResponsesEvent {
    #[serde(rename = "type")]
    pub(super) kind: Lenient<String>,
    pub(super) delta: Lenient<String>,
    pub(super) item_id: Lenient<String>,
    pub(super) summary_index: Lenient<u64>,
    pub(super) output_index: Lenient<Option<u64>>,
    /// Kept as it came: finished items are replayed on the next request.
    pub(super) item: Value,
    pub(super) response: Lenient<ResponseObject>,
    pub(super) message: Lenient<Option<String>>,
}

/// The response as the closing event gives it.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ResponseObject {
    /// Kept as it came, like the streamed items.
    pub(super) output: Value,
    pub(super) model: Lenient<Option<String>>,
    pub(super) usage: Lenient<ResponseUsage>,
    /// The tier that served it, which may not be the one asked for.
    pub(super) service_tier: Lenient<String>,
    pub(super) incomplete_details: Lenient<IncompleteDetails>,
    pub(super) error: Lenient<ResponseError>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct IncompleteDetails {
    pub(super) reason: Lenient<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ResponseError {
    pub(super) message: Lenient<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ResponseUsage {
    pub(super) input_tokens: Lenient<u64>,
    pub(super) output_tokens: Lenient<u64>,
    pub(super) input_tokens_details: Lenient<InputTokensDetails>,
    /// What xAI charged, in ten-billionths of a US dollar.
    pub(super) cost_in_usd_ticks: Lenient<Option<u64>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct InputTokensDetails {
    pub(super) cached_tokens: Lenient<u64>,
    pub(super) cache_write_tokens: Lenient<u64>,
}

impl From<&ResponseUsage> for Usage {
    fn from(usage: &ResponseUsage) -> Self {
        let details = &usage.input_tokens_details;
        Self::from_prompt(
            *usage.input_tokens,
            *details.cached_tokens,
            *details.cache_write_tokens,
            *usage.output_tokens,
        )
    }
}

impl ResponseUsage {
    const PICODOLLARS_PER_TICK: u64 = 100;

    /// What the call cost, when the provider says it.
    pub(super) fn reported_cost(&self) -> Option<Cost> {
        let ticks = (*self.cost_in_usd_ticks)?;
        Some(Cost::from_picodollars(
            ticks.saturating_mul(Self::PICODOLLARS_PER_TICK),
        ))
    }
}

/// What the app reads of an output item (reasoning, a message or a function call).
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct OutputItem {
    #[serde(rename = "type")]
    pub(super) kind: Lenient<String>,
    pub(super) summary: LenientList<SummaryPart>,
    pub(super) content: LenientList<ItemContent>,
    pub(super) call_id: Lenient<String>,
    pub(super) name: Lenient<String>,
    pub(super) arguments: Lenient<String>,
}

impl OutputItem {
    /// What the user sees of it; `None` when it shows nothing.
    pub(super) fn block(&self, thinking_ms: Option<u64>) -> Option<Block> {
        match self.kind.as_str() {
            "reasoning" => {
                let text = self.summary_text();
                (!text.trim().is_empty()).then_some(Block::Thinking {
                    text,
                    duration_ms: thinking_ms,
                })
            }
            "message" => {
                let text: String = self
                    .contents("output_text")
                    .map(|content| content.text.as_str())
                    .collect();
                (!text.is_empty()).then_some(Block::Text { text })
            }
            "function_call" => Some(Block::ToolUse {
                id: self.call_id.to_string(),
                name: self.name.to_string(),
                input: ToolInput::from_arguments(&self.arguments),
            }),
            _ => None,
        }
    }

    /// The reasoning summary, one paragraph per part.
    fn summary_text(&self) -> String {
        self.summary
            .iter()
            .filter_map(|part| part.text.as_deref())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// The contents of one kind in a message.
    pub(super) fn contents<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a ItemContent> {
        self.content.iter().filter(move |content| *content.kind == kind)
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct SummaryPart {
    pub(super) text: Lenient<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct ItemContent {
    #[serde(rename = "type")]
    pub(super) kind: Lenient<String>,
    pub(super) text: Lenient<String>,
    pub(super) refusal: Lenient<String>,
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
}
