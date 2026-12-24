use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CloneRepositoryInput<'a> {
    pub url: &'a str,
    /// An existing folder.
    pub parent: &'a str,
    /// The new folder in it.
    pub folder: &'a str,
}

/// Clones a repository into a new folder.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CloneRepository: Send + Sync {
    async fn execute<'a>(&self, input: CloneRepositoryInput<'a>) -> GitResult<()>;
}
