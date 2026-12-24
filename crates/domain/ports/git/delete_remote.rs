use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteRemoteInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
}

/// Forgets a remote and its remote-tracking branches.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteRemote: Send + Sync {
    async fn execute<'a>(&self, input: DeleteRemoteInput<'a>) -> GitResult<()>;
}
