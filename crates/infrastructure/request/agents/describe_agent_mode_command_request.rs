use crate::request::AgentModeRequest;

/// Input of [`describe_agent_mode_command`](crate::commands::agents::describe_agent_mode_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DescribeAgentModeCommandRequest {
    pub agent_mode: AgentModeRequest,
}
