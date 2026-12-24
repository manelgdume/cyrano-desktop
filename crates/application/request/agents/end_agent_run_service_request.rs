use cyrano_domain::entities::AgentRunId;
use cyrano_domain::value_objects::AgentRunEnd;

/// What [`EndAgentRunService`](crate::services::EndAgentRunService) takes.
pub struct EndAgentRunServiceRequest {
    pub run_id: AgentRunId,
    pub end: AgentRunEnd,
}
