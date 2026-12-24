use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ListCheckpointsInput<'a> {
    pub dir: &'a str,
    /// [`CheckpointName::session_prefix`](crate::value_objects::CheckpointName::session_prefix).
    pub prefix: &'a str,
}

/// The names of the checkpoints under `prefix`. None outside a git repository.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListCheckpoints: Send + Sync {
    async fn execute<'a>(&self, input: ListCheckpointsInput<'a>) -> GitResult<Vec<String>>;
}
