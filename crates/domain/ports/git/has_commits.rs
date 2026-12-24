use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Whether a repository has a first commit: a freshly `git init`-ed one has none, so no
/// branch or worktree can start from it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait HasCommits: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<bool>;
}
