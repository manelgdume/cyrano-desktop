use crate::entities::SessionId;
use async_trait::async_trait;

/// Ends the background commands of a session, and forgets them.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait StopSessionCommands: Send + Sync {
    async fn execute(&self, session_id: SessionId);
}
