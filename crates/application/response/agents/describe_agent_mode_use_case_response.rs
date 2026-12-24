use cyrano_domain::entities::ToolSpec;
use cyrano_domain::value_objects::PromptVariable;

/// What [`DescribeAgentModeUseCase`](crate::use_cases::agents::DescribeAgentModeUseCase) gives back.
pub struct DescribeAgentModeUseCaseResponse {
    /// The prompt the mode starts with, before the user edits it.
    pub default_prompt: String,
    /// The `{{variables}}` a prompt can use.
    pub variables: Vec<PromptVariable>,
    /// Built-in tools of the mode, then the tools of the MCP plugins enabled app-wide.
    pub tools: Vec<ToolSpec>,
}
