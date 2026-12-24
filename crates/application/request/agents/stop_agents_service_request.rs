use cyrano_domain::entities::SessionId;

/// What [`StopAgentsService`](crate::services::StopAgentsService) takes.
pub struct StopAgentsServiceRequest {
    /// Those whose agent is not working are left as they are.
    pub session_ids: Vec<SessionId>,
}
