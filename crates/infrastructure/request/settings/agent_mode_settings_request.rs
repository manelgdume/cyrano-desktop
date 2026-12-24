use cyrano_domain::entities::AgentModeSettings;
use serde::Deserialize;

/// What the user changed in one agent mode.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgentModeSettingsRequest {
    /// The user's prompt, with `{{variables}}`; `null` uses the mode's default.
    pub prompt: Option<String>,
}

impl From<AgentModeSettingsRequest> for AgentModeSettings {
    fn from(settings: AgentModeSettingsRequest) -> Self {
        Self {
            prompt: settings.prompt,
        }
    }
}
