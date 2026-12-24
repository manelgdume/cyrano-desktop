use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct PushToRemoteInput<'a> {
    pub dir: &'a str,
    pub remote: &'a str,
}

/// Pushes the current branch to a remote, following it there if it followed none.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PushToRemote: Send + Sync {
    async fn execute<'a>(&self, input: PushToRemoteInput<'a>) -> GitResult<()>;
}
