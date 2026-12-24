use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct HasCheckpointInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
}

/// Whether a checkpoint with that name exists.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait HasCheckpoint: Send + Sync {
    async fn execute<'a>(&self, input: HasCheckpointInput<'a>) -> GitResult<bool>;
}
