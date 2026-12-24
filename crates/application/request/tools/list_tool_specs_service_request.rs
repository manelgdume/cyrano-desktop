use cyrano_domain::value_objects::{AgentMode, AgentRole};

/// What [`ListToolSpecsService`](crate::services::ListToolSpecsService) takes.
pub struct ListToolSpecsServiceRequest {
    pub agent_mode: AgentMode,
    pub role: AgentRole,
}
