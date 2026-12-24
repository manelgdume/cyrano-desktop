use cyrano_domain::value_objects::AgentMode;

/// What [`DescribeAgentModeUseCase`](crate::use_cases::agents::DescribeAgentModeUseCase) takes.
pub struct DescribeAgentModeUseCaseRequest {
    pub agent_mode: AgentMode,
}
