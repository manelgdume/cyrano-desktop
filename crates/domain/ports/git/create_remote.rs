use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CreateRemoteInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
    pub url: &'a str,
}

/// Adds a remote, without fetching from it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CreateRemote: Send + Sync {
    async fn execute<'a>(&self, input: CreateRemoteInput<'a>) -> GitResult<()>;
}
