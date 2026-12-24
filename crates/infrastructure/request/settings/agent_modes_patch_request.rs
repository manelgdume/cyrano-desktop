use crate::request::AgentModeSettingsRequest;
use cyrano_domain::entities::AgentModeSettings;
use cyrano_domain::value_objects::AgentMode;
use serde::Deserialize;

/// The agent modes whose settings change; the others keep theirs.
#[derive(Debug, Clone, Default, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentModesPatchRequest {
    #[specta(optional)]
    pub ask: Option<AgentModeSettingsRequest>,
    #[specta(optional)]
    pub agent: Option<AgentModeSettingsRequest>,
    #[specta(optional)]
    pub plan: Option<AgentModeSettingsRequest>,
}

impl From<AgentModesPatchRequest> for Vec<(AgentMode, AgentModeSettings)> {
    fn from(patch: AgentModesPatchRequest) -> Self {
        [
            (AgentMode::Ask, patch.ask),
            (AgentMode::Agent, patch.agent),
            (AgentMode::Plan, patch.plan),
        ]
        .into_iter()
        .filter_map(|(mode, m)| m.map(|m| (mode, m.into())))
        .collect()
    }
}
