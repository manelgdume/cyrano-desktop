use cyrano_domain::value_objects::AgentMode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum AgentModeRequest {
    Ask,
    Agent,
    Plan,
}

impl From<AgentModeRequest> for AgentMode {
    fn from(mode: AgentModeRequest) -> Self {
        match mode {
            AgentModeRequest::Ask => Self::Ask,
            AgentModeRequest::Agent => Self::Agent,
            AgentModeRequest::Plan => Self::Plan,
        }
    }
}
