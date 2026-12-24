use crate::entities::Branch;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The branches of the repository at `dir`: the checked-out one first, then the local ones,
/// then the remote-tracking ones, each by latest commit.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListBranches: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Branch>>;
}
