use crate::request::{DescribeAgentModeUseCaseRequest, ListToolSpecsServiceRequest};
use crate::response::DescribeAgentModeUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListToolSpecsService;
use cyrano_domain::value_objects::{AgentRole, PromptVariable};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`DescribeAgentModeUseCase`] needs.
pub struct DescribeAgentModeUseCaseDeps {
    pub tool_specs: Arc<ListToolSpecsService>,
}

/// What the prompt editor needs for an agent mode: its default prompt, the variables a prompt
/// can use, and the tools the mode has under the app-wide plugins.
pub struct DescribeAgentModeUseCase {
    deps: DescribeAgentModeUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl DescribeAgentModeUseCase {
    pub fn new(deps: DescribeAgentModeUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: DescribeAgentModeUseCaseRequest,
    ) -> Result<DescribeAgentModeUseCaseResponse, DomainError> {
        let DescribeAgentModeUseCaseRequest { agent_mode } = request;
        let tools = self
            .deps
            .tool_specs
            .execute(ListToolSpecsServiceRequest {
                agent_mode,
                role: AgentRole::Main,
            })
            .await
            .specs;
        Ok(DescribeAgentModeUseCaseResponse {
            default_prompt: agent_mode.default_prompt(),
            variables: PromptVariable::ALL.to_vec(),
            tools,
        })
    }
}

#[cfg(test)]
#[path = "describe_agent_mode_use_case_tests.rs"]
mod tests;
