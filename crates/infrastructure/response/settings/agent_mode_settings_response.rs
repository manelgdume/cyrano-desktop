use cyrano_domain::entities::AgentModeSettings;
use serde::Serialize;

/// What the user changed in one agent mode.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgentModeSettingsResponse {
    /// The user's prompt, with `{{variables}}`; `null` when the mode uses its default.
    pub prompt: Option<String>,
}

impl From<AgentModeSettings> for AgentModeSettingsResponse {
    fn from(settings: AgentModeSettings) -> Self {
        Self {
            prompt: settings.prompt,
        }
    }
}
