use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Takes the last commit back, leaving its changes staged, and gives its message.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait UndoCommit: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<String>;
}
