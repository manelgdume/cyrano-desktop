use crate::exceptions::GitResult;
use crate::value_objects::FetchScope;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct FetchRemoteInput<'a> {
    pub dir: &'a str,
    pub scope: &'a FetchScope,
}

/// Updates the remote-tracking branches.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait FetchRemote: Send + Sync {
    async fn execute<'a>(&self, input: FetchRemoteInput<'a>) -> GitResult<()>;
}
