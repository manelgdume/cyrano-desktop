use crate::value_objects::Effort;
use serde::{Deserialize, Serialize};

/// What a model lets the user tune in the composer.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ModelOptions {
    /// Reasoning levels it accepts, lowest first; empty when it has no reasoning control.
    pub efforts: Vec<Effort>,
    /// Has a faster, pricier tier: Anthropic `speed: fast`, OpenAI `service_tier: priority`.
    pub fast: bool,
    /// Input-token thresholds at which the provider can compact older context on its own
    /// (Anthropic `compact_20260112`, OpenAI `context_management`), lowest first; empty when
    /// the API has no such option.
    #[serde(default)]
    pub compaction: Vec<u64>,
}
