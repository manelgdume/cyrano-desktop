use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteRemoteTagInput<'a> {
    pub dir: &'a str,
    pub remote: &'a str,
    pub name: &'a str,
}

/// Deletes a tag from a remote.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteRemoteTag: Send + Sync {
    async fn execute<'a>(&self, input: DeleteRemoteTagInput<'a>) -> GitResult<()>;
}
