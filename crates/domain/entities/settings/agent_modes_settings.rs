use crate::entities::AgentModeSettings;
use crate::value_objects::AgentMode;
use serde::{Deserialize, Serialize};

/// The user's changes to each agent mode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentModesSettings {
    pub ask: AgentModeSettings,
    pub agent: AgentModeSettings,
    pub plan: AgentModeSettings,
}

impl AgentModesSettings {
    pub fn get(&self, mode: AgentMode) -> &AgentModeSettings {
        match mode {
            AgentMode::Ask => &self.ask,
            AgentMode::Agent => &self.agent,
            AgentMode::Plan => &self.plan,
        }
    }

    pub fn get_mut(&mut self, mode: AgentMode) -> &mut AgentModeSettings {
        match mode {
            AgentMode::Ask => &mut self.ask,
            AgentMode::Agent => &mut self.agent,
            AgentMode::Plan => &mut self.plan,
        }
    }
}
