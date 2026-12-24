use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct WriteFileInput<'a> {
    pub root: &'a str,
    pub path: &'a str,
    pub content: &'a str,
}

/// Writes a text file, creating parent directories as needed.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait WriteFile: Send + Sync {
    async fn execute<'a>(&self, input: WriteFileInput<'a>) -> WorkspaceResult<()>;
}
