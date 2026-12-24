use cyrano_domain::value_objects::AgentMode;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum AgentModeResponse {
    Ask,
    Agent,
    Plan,
}

impl From<AgentMode> for AgentModeResponse {
    fn from(mode: AgentMode) -> Self {
        match mode {
            AgentMode::Ask => Self::Ask,
            AgentMode::Agent => Self::Agent,
            AgentMode::Plan => Self::Plan,
        }
    }
}
