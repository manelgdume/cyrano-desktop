use cyrano_domain::entities::Session;

/// What [`GetSessionService`](crate::services::GetSessionService) gives back.
pub struct GetSessionServiceResponse {
    pub session: Session,
}
