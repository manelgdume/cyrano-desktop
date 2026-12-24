use cyrano_domain::entities::SessionId;

/// What [`GetSessionService`](crate::services::GetSessionService) takes.
pub struct GetSessionServiceRequest {
    pub id: SessionId,
}
