use crate::entities::Worktree;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The worktrees of the repository at `dir`, its own folder first.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListWorktrees: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Worktree>>;
}
