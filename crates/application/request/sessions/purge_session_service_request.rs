use cyrano_domain::entities::Session;

/// What [`PurgeSessionService`](crate::services::PurgeSessionService) takes.
pub struct PurgeSessionServiceRequest<'a> {
    pub session: &'a Session,
}
