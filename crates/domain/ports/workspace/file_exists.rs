use crate::entities::WorkspacePath;
use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

/// Whether a file or directory exists.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait FileExists: Send + Sync {
    async fn execute<'a>(&self, path: WorkspacePath<'a>) -> WorkspaceResult<bool>;
}
