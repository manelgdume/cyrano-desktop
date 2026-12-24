use cyrano_domain::entities::Session;

/// What [`UpdateSessionService`](crate::services::UpdateSessionService) gives back.
#[derive(Debug)]
pub struct UpdateSessionServiceResponse {
    /// With the changes, and with what others changed meanwhile.
    pub session: Session,
}
