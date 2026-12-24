use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ListRemoteTagsInput<'a> {
    pub dir: &'a str,
    pub remote: &'a str,
}

/// The names of the tags a remote has, asking it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListRemoteTags: Send + Sync {
    async fn execute<'a>(&self, input: ListRemoteTagsInput<'a>) -> GitResult<Vec<String>>;
}
