use crate::entities::WorkspacePath;
use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

/// Reads a file of any sort, as it is.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ReadBinaryFile: Send + Sync {
    async fn execute<'a>(&self, path: WorkspacePath<'a>) -> WorkspaceResult<Vec<u8>>;
}
