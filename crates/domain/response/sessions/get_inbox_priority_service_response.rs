use crate::entities::SessionOverview;

/// What [`GetInboxPriorityService`](crate::services::GetInboxPriorityService) gives back.
pub struct GetInboxPriorityServiceResponse {
    pub sessions: Vec<SessionOverview>,
}
