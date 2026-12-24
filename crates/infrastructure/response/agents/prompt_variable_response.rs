use cyrano_domain::value_objects::PromptVariable;
use serde::Serialize;

/// A `{{variable}}` an agent mode's prompt can use.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PromptVariableResponse {
    /// How it is written in the prompt: `{{project}}`.
    pub placeholder: String,
    /// What a session puts in its place.
    pub description: String,
}

impl From<PromptVariable> for PromptVariableResponse {
    fn from(variable: PromptVariable) -> Self {
        Self {
            placeholder: variable.placeholder(),
            description: variable.description().to_string(),
        }
    }
}
