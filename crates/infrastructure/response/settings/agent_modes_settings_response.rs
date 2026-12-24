use crate::response::AgentModeSettingsResponse;
use cyrano_domain::entities::AgentModesSettings;
use serde::Serialize;

/// The user's changes to each agent mode.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgentModesSettingsResponse {
    pub ask: AgentModeSettingsResponse,
    pub agent: AgentModeSettingsResponse,
    pub plan: AgentModeSettingsResponse,
}

impl From<AgentModesSettings> for AgentModesSettingsResponse {
    fn from(settings: AgentModesSettings) -> Self {
        Self {
            ask: settings.ask.into(),
            agent: settings.agent.into(),
            plan: settings.plan.into(),
        }
    }
}
