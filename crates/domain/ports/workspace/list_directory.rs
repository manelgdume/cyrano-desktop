use crate::entities::{DirEntry, WorkspacePath};
use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

/// Entries of a directory.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListDirectory: Send + Sync {
    async fn execute<'a>(&self, path: WorkspacePath<'a>) -> WorkspaceResult<Vec<DirEntry>>;
}
