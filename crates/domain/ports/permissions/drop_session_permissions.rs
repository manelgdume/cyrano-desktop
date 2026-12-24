use crate::entities::SessionId;

/// Drops a session's waiting requests; their waiters see `None`.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait DropSessionPermissions: Send + Sync {
    fn execute(&self, session_id: SessionId);
}
