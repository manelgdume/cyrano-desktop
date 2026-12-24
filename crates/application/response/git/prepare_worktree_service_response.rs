use cyrano_domain::entities::Session;

/// What [`PrepareWorktreeService`](crate::services::PrepareWorktreeService) gives back.
pub struct PrepareWorktreeServiceResponse {
    pub session: Session,
}
