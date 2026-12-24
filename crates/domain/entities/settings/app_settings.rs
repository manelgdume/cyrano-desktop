use crate::entities::{AgentModeSettings, AgentModesSettings, CustomEndpoint, LocalServer};
use crate::exceptions::SettingsError;
use crate::value_objects::{AgentMode, Effort, ModelRef, PermissionMode, Theme};
use serde::{Deserialize, Serialize};

/// App-wide preferences. Cyrano works without an account: all of this stays local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub profile_name: Option<String>,
    pub theme: Theme,
    pub language: String,
    /// When agents ask before acting, in every project.
    pub permission_mode: PermissionMode,
    pub max_parallel_agents: u8,
    pub worktree_per_agent: bool,
    /// Model for new sessions; `None` picks the first available one.
    pub default_model: Option<ModelRef>,
    pub effort: Effort,
    /// Models hidden from the picker (`provider/model` keys).
    pub hidden_models: Vec<String>,
    pub local_servers: Vec<LocalServer>,
    pub custom_endpoints: Vec<CustomEndpoint>,
    /// The user's prompt of each agent mode.
    pub agent_modes: AgentModesSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            profile_name: None,
            theme: Theme::Dark,
            language: "en".into(),
            permission_mode: PermissionMode::Allowlist,
            max_parallel_agents: 4,
            worktree_per_agent: true,
            default_model: None,
            effort: Effort::High,
            hidden_models: Vec::new(),
            local_servers: LocalServer::defaults(),
            custom_endpoints: Vec::new(),
            agent_modes: AgentModesSettings::default(),
        }
    }
}

impl Settings {
    pub const MAX_PARALLEL_RANGE: std::ops::RangeInclusive<u8> = 1..=16;
    pub const LANGUAGES: [&'static str; 2] = ["en", "es"];

    /// Normalizes and validates user input.
    pub fn validated(mut self) -> Result<Self, SettingsError> {
        self.clean_profile_name()?;
        self.check_parallel_agents()?;
        self.check_language()?;
        self.check_urls()?;
        self.clean_mode_prompts()?;
        Ok(self)
    }

    /// A blank name is no name.
    fn clean_profile_name(&mut self) -> Result<(), SettingsError> {
        self.profile_name = self
            .profile_name
            .take()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty());
        match &self.profile_name {
            Some(name) if name.chars().count() > 64 => Err(SettingsError::InvalidValue {
                field: "settings.profile_name",
                reason: "at most 64 characters".into(),
            }),
            _ => Ok(()),
        }
    }

    fn check_parallel_agents(&self) -> Result<(), SettingsError> {
        if Self::MAX_PARALLEL_RANGE.contains(&self.max_parallel_agents) {
            return Ok(());
        }
        Err(SettingsError::InvalidValue {
            field: "settings.max_parallel_agents",
            reason: "must be between 1 and 16".into(),
        })
    }

    fn check_language(&self) -> Result<(), SettingsError> {
        if Self::LANGUAGES.contains(&self.language.as_str()) {
            return Ok(());
        }
        Err(SettingsError::InvalidValue {
            field: "settings.language",
            reason: format!("unsupported language `{}`", self.language),
        })
    }

    fn check_urls(&self) -> Result<(), SettingsError> {
        let servers = self.local_servers.iter().map(|server| &server.base_url);
        let endpoints = self.custom_endpoints.iter().map(|endpoint| &endpoint.base_url);
        match servers
            .chain(endpoints)
            .find(|url| !(url.starts_with("http://") || url.starts_with("https://")))
        {
            Some(url) => Err(SettingsError::InvalidValue {
                field: "settings.base_url",
                reason: format!("`{url}` must start with http:// or https://"),
            }),
            None => Ok(()),
        }
    }

    /// A blank prompt, or one equal to the default, goes back to the default.
    fn clean_mode_prompts(&mut self) -> Result<(), SettingsError> {
        for mode in AgentMode::ALL {
            let settings = self.agent_modes.get_mut(mode);
            settings.prompt = settings
                .prompt
                .take()
                .filter(|prompt| !prompt.trim().is_empty() && *prompt != mode.default_prompt());
            let length = settings
                .prompt
                .as_ref()
                .map_or(0, |prompt| prompt.chars().count());
            if length > AgentModeSettings::MAX_PROMPT {
                return Err(SettingsError::InvalidValue {
                    field: "settings.agent_modes.prompt",
                    reason: format!("at most {} characters", AgentModeSettings::MAX_PROMPT),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_blank_name_to_none() {
        let settings = Settings {
            profile_name: Some("   ".into()),
            ..Settings::default()
        };

        assert_eq!(settings.validated().unwrap().profile_name, None);
    }

    #[test]
    fn mode_prompts_equal_to_the_default_are_dropped() {
        let mut settings = Settings::default();
        settings.agent_modes.agent.prompt = Some(AgentMode::Agent.default_prompt());
        settings.agent_modes.ask.prompt = Some("  ".into());
        settings.agent_modes.plan.prompt = Some("Plan carefully in {{project}}.".into());

        let modes = settings.validated().unwrap().agent_modes;

        assert_eq!(modes.agent.prompt, None);
        assert_eq!(modes.ask.prompt, None);
        assert!(modes.plan.prompt.is_some());
    }

    #[test]
    fn rejects_out_of_range_parallelism() {
        let settings = Settings {
            max_parallel_agents: 0,
            ..Settings::default()
        };

        assert!(matches!(
            settings.validated(),
            Err(SettingsError::InvalidValue {
                field: "settings.max_parallel_agents",
                ..
            })
        ));
    }
}
