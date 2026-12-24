use crate::value_objects::{ModelInputs, ModelOptions, ModelRef};
use serde::{Deserialize, Serialize};

/// A model that can be picked, with what the composer needs to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub model: ModelRef,
    pub label: String,
    /// Context window in tokens.
    pub context_window: u64,
    /// Served by a local server (Ollama, LM Studio, a custom endpoint).
    pub local: bool,
    /// What it lets the user tune; filled in by [`crate::services::GetModelOptionsService`].
    #[serde(default)]
    pub options: ModelOptions,
    /// The files it takes, when the provider says; filled in by
    /// [`crate::services::GetModelInputsService`] otherwise.
    #[serde(default)]
    pub inputs: Option<ModelInputs>,
}
