use cyrano_domain::entities::SessionId;
use cyrano_domain::value_objects::SessionChanges;

#[derive(Debug, Clone)]
pub struct UpdateSessionUseCaseRequest {
    pub session_id: SessionId,
    pub changes: SessionChanges,
}
