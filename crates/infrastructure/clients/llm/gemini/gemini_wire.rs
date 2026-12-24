//! What Gemini says, as JSON.

use cyrano_domain::value_objects::Usage;
use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::Value;

/// One event of a streamed reply.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct GeminiEvent {
    pub(super) prompt_feedback: Lenient<PromptFeedback>,
    pub(super) model_version: Lenient<Option<String>>,
    #[serde(deserialize_with = "Lenient::present")]
    pub(super) usage_metadata: Option<UsageMetadata>,
    pub(super) candidates: LenientList<Candidate>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PromptFeedback {
    pub(super) block_reason: Lenient<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct UsageMetadata {
    pub(super) prompt_token_count: Lenient<u64>,
    pub(super) tool_use_prompt_token_count: Lenient<u64>,
    pub(super) candidates_token_count: Lenient<u64>,
    pub(super) thoughts_token_count: Lenient<u64>,
    pub(super) cached_content_token_count: Lenient<u64>,
}

impl From<&UsageMetadata> for Usage {
    fn from(usage: &UsageMetadata) -> Self {
        Self::from_prompt(
            *usage.prompt_token_count + *usage.tool_use_prompt_token_count,
            *usage.cached_content_token_count,
            0,
            *usage.candidates_token_count + *usage.thoughts_token_count,
        )
    }
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Candidate {
    pub(super) content: Lenient<Content>,
    pub(super) finish_reason: Lenient<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Content {
    /// Kept as they came: they are replayed with their thought signatures.
    pub(super) parts: Value,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Part {
    pub(super) text: Lenient<String>,
    pub(super) thought: Lenient<bool>,
    #[serde(deserialize_with = "Lenient::present")]
    pub(super) function_call: Option<FunctionCall>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct FunctionCall {
    pub(super) id: Lenient<Option<String>>,
    pub(super) name: Lenient<String>,
    pub(super) args: Value,
}

/// One page of `GET /models`.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ModelPage {
    pub(super) models: LenientList<Value>,
    pub(super) next_page_token: Lenient<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ListedModel {
    /// `models/<id>`.
    pub(super) name: Lenient<Option<String>>,
    pub(super) display_name: Lenient<Option<String>>,
    pub(super) input_token_limit: Lenient<Option<u64>>,
    pub(super) supported_generation_methods: LenientList<String>,
}
