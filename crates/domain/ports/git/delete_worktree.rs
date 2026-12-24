use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteWorktreeInput<'a> {
    pub repo: &'a str,
    pub path: &'a str,
    /// Also removes uncommitted work and a folder git no longer tracks.
    pub force: bool,
}

/// Removes a worktree (its branch stays).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteWorktree: Send + Sync {
    async fn execute<'a>(&self, input: DeleteWorktreeInput<'a>) -> GitResult<()>;
}
