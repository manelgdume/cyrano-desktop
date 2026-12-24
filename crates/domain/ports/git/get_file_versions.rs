use crate::entities::FileVersions;
use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct GetFileVersionsInput<'a> {
    pub dir: &'a str,
    pub path: &'a str,
}

/// A file at HEAD, in the index and in the working tree.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetFileVersions: Send + Sync {
    async fn execute<'a>(&self, input: GetFileVersionsInput<'a>) -> GitResult<FileVersions>;
}
