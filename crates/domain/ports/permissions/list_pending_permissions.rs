use crate::entities::{PermissionRequest, SessionId};

/// Requests of a session still waiting for an answer.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ListPendingPermissions: Send + Sync {
    fn execute(&self, session_id: SessionId) -> Vec<PermissionRequest>;
}
