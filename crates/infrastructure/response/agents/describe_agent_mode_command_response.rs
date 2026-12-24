use crate::response::{PromptVariableResponse, ToolSpecResponse};
use cyrano_application::response::DescribeAgentModeUseCaseResponse;
use serde::Serialize;

/// Output of [`describe_agent_mode_command`](crate::commands::agents::describe_agent_mode_command).
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DescribeAgentModeCommandResponse {
    /// The prompt the mode starts with, before the user edits it.
    pub default_prompt: String,
    /// The `{{variables}}` a prompt can use.
    pub variables: Vec<PromptVariableResponse>,
    /// Every tool of the mode, plugins included.
    pub tools: Vec<ToolSpecResponse>,
}

impl From<DescribeAgentModeUseCaseResponse> for DescribeAgentModeCommandResponse {
    fn from(response: DescribeAgentModeUseCaseResponse) -> Self {
        Self {
            default_prompt: response.default_prompt,
            variables: response.variables.into_iter().map(Into::into).collect(),
            tools: response.tools.into_iter().map(Into::into).collect(),
        }
    }
}
