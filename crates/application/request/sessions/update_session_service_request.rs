use cyrano_domain::entities::SessionId;
use cyrano_domain::value_objects::SessionChanges;

/// What [`UpdateSessionService`](crate::services::UpdateSessionService) takes.
pub struct UpdateSessionServiceRequest {
    pub session_id: SessionId,
    pub changes: SessionChanges,
}
