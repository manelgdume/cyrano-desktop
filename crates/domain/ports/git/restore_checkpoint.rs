use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct RestoreCheckpointInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
}

/// Puts the whole working tree back as it was at the checkpoint: changed files get their old
/// content, files created since are deleted, staged changes are unstaged. HEAD stays.
/// `false` when there is no such checkpoint.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RestoreCheckpoint: Send + Sync {
    async fn execute<'a>(&self, input: RestoreCheckpointInput<'a>) -> GitResult<bool>;
}
