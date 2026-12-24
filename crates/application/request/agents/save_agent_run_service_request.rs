use cyrano_domain::entities::AgentRun;

/// What [`SaveAgentRunService`](crate::services::SaveAgentRunService) takes.
pub struct SaveAgentRunServiceRequest<'a> {
    pub run: &'a AgentRun,
}
