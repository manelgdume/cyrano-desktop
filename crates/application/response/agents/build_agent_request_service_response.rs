use cyrano_domain::entities::LlmRequest;

/// What [`BuildAgentRequestService`](crate::services::BuildAgentRequestService) returns.
pub struct BuildAgentRequestServiceResponse {
    pub request: LlmRequest,
}
