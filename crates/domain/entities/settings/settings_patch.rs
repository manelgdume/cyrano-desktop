use crate::entities::{AgentModeSettings, CustomEndpoint, LocalServer, Settings};
use crate::value_objects::{AgentMode, Change, Effort, ModelRef, PermissionMode, Theme};

/// The settings the user changed, and only those: everything left out keeps its stored
/// value, so two screens saving at once never undo each other.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsPatch {
    pub profile_name: Change<String>,
    pub theme: Option<Theme>,
    pub language: Option<String>,
    pub permission_mode: Option<PermissionMode>,
    pub max_parallel_agents: Option<u8>,
    pub worktree_per_agent: Option<bool>,
    /// Reset goes back to the first available model.
    pub default_model: Change<ModelRef>,
    pub effort: Option<Effort>,
    pub hidden_models: Option<Vec<String>>,
    pub local_servers: Option<Vec<LocalServer>>,
    pub custom_endpoints: Option<Vec<CustomEndpoint>>,
    /// The modes whose settings change.
    pub agent_modes: Vec<(AgentMode, AgentModeSettings)>,
}

impl SettingsPatch {
    /// `settings` with the changes applied; not validated yet.
    pub fn apply_to(self, mut settings: Settings) -> Settings {
        self.profile_name.apply_to(&mut settings.profile_name);
        if let Some(theme) = self.theme {
            settings.theme = theme;
        }
        if let Some(language) = self.language {
            settings.language = language;
        }
        if let Some(permission_mode) = self.permission_mode {
            settings.permission_mode = permission_mode;
        }
        if let Some(max_parallel_agents) = self.max_parallel_agents {
            settings.max_parallel_agents = max_parallel_agents;
        }
        if let Some(worktree_per_agent) = self.worktree_per_agent {
            settings.worktree_per_agent = worktree_per_agent;
        }
        self.default_model.apply_to(&mut settings.default_model);
        if let Some(effort) = self.effort {
            settings.effort = effort;
        }
        if let Some(hidden_models) = self.hidden_models {
            settings.hidden_models = hidden_models;
        }
        if let Some(local_servers) = self.local_servers {
            settings.local_servers = local_servers;
        }
        if let Some(custom_endpoints) = self.custom_endpoints {
            settings.custom_endpoints = custom_endpoints;
        }
        for (mode, mode_settings) in self.agent_modes {
            *settings.agent_modes.get_mut(mode) = mode_settings;
        }
        settings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_only_what_it_names() {
        let stored = Settings {
            worktree_per_agent: false,
            hidden_models: vec!["openai/gpt-6".into()],
            ..Settings::default()
        };
        let patch = SettingsPatch {
            theme: Some(Theme::Light),
            agent_modes: vec![(
                AgentMode::Plan,
                AgentModeSettings {
                    prompt: Some("Plan.".into()),
                },
            )],
            ..SettingsPatch::default()
        };

        let next = patch.apply_to(stored.clone());

        assert_eq!(next.theme, Theme::Light);
        assert_eq!(next.agent_modes.plan.prompt.as_deref(), Some("Plan."));
        assert!(!next.worktree_per_agent);
        assert_eq!(next.hidden_models, stored.hidden_models);
        assert_eq!(next.agent_modes.ask, stored.agent_modes.ask);
    }
}
