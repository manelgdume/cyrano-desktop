use crate::response::{
    AgentModesSettingsResponse, CustomEndpointResponse, EffortResponse, LocalServerResponse,
    PermissionModeResponse, ThemeResponse,
};
use cyrano_domain::entities::Settings;
use cyrano_domain::value_objects::Theme;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResponse {
    pub profile_name: Option<String>,
    pub theme: ThemeResponse,
    pub language: String,
    pub permission_mode: PermissionModeResponse,
    pub max_parallel_agents: u8,
    pub worktree_per_agent: bool,
    pub default_model: Option<String>,
    pub effort: EffortResponse,
    pub hidden_models: Vec<String>,
    pub local_servers: Vec<LocalServerResponse>,
    pub custom_endpoints: Vec<CustomEndpointResponse>,
    pub agent_modes: AgentModesSettingsResponse,
}

impl From<Settings> for SettingsResponse {
    fn from(settings: Settings) -> Self {
        Self {
            profile_name: settings.profile_name,
            theme: match settings.theme {
                Theme::Dark => ThemeResponse::Dark,
                Theme::Light => ThemeResponse::Light,
                Theme::System => ThemeResponse::System,
            },
            language: settings.language,
            permission_mode: settings.permission_mode.into(),
            max_parallel_agents: settings.max_parallel_agents,
            worktree_per_agent: settings.worktree_per_agent,
            default_model: settings.default_model.map(|model| model.key()),
            effort: settings.effort.into(),
            hidden_models: settings.hidden_models,
            local_servers: settings
                .local_servers
                .into_iter()
                .map(|server| LocalServerResponse {
                    id: server.id,
                    label: server.label,
                    base_url: server.base_url,
                    enabled: server.enabled,
                })
                .collect(),
            custom_endpoints: settings
                .custom_endpoints
                .into_iter()
                .map(|endpoint| CustomEndpointResponse {
                    id: endpoint.id.to_string(),
                    name: endpoint.name,
                    base_url: endpoint.base_url,
                })
                .collect(),
            agent_modes: settings.agent_modes.into(),
        }
    }
}
