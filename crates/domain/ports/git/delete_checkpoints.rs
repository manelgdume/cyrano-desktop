use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteCheckpointsInput<'a> {
    pub dir: &'a str,
    /// [`CheckpointName::session_prefix`](crate::value_objects::CheckpointName::session_prefix).
    pub prefix: &'a str,
}

/// Deletes every checkpoint under `prefix`, so git can collect their files.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteCheckpoints: Send + Sync {
    async fn execute<'a>(&self, input: DeleteCheckpointsInput<'a>) -> GitResult<()>;
}
