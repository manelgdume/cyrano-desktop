use crate::request::BuildAgentRequestServiceRequest;
use cyrano_domain::entities::AgentRunId;

/// What [`AskAgentModelService`](crate::services::AskAgentModelService) takes.
pub struct AskAgentModelServiceRequest<'a> {
    pub run_id: AgentRunId,
    pub conversation: BuildAgentRequestServiceRequest<'a>,
}
