use crate::entities::SessionOverview;

/// What [`GetInboxPriorityService`](crate::services::GetInboxPriorityService) takes.
pub struct GetInboxPriorityServiceRequest {
    pub sessions: Vec<SessionOverview>,
}
