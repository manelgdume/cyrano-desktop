use crate::entities::WorkspacePath;
use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

/// Reads a text file.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ReadFile: Send + Sync {
    async fn execute<'a>(&self, path: WorkspacePath<'a>) -> WorkspaceResult<String>;
}
