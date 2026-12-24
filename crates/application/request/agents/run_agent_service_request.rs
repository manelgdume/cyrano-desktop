use cyrano_domain::entities::AgentRun;

/// What [`RunAgentService`](crate::services::RunAgentService) takes.
pub struct RunAgentServiceRequest {
    /// It has started.
    pub run: AgentRun,
}
