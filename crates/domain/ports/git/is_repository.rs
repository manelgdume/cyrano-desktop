use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Whether a directory is a git repository (or one of its worktrees).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait IsRepository: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<bool>;
}
