use crate::exceptions::WorkspaceResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct GlobFilesInput<'a> {
    pub root: &'a str,
    pub pattern: &'a str,
    pub limit: usize,
}

/// Paths relative to `root` matching a glob, honoring `.gitignore`.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GlobFiles: Send + Sync {
    async fn execute<'a>(&self, input: GlobFilesInput<'a>) -> WorkspaceResult<Vec<String>>;
}
