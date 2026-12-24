use cyrano_domain::value_objects::AgentRunEnd;

/// What [`RunAgentService`](crate::services::RunAgentService) gives back.
pub struct RunAgentServiceResponse {
    /// How the run ended, still to be saved.
    pub end: AgentRunEnd,
}
