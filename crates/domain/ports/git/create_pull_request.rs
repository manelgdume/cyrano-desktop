use crate::entities::PullRequest;
use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CreatePullRequestInput<'a> {
    pub dir: &'a str,
    pub base: &'a str,
    pub title: &'a str,
    pub body: &'a str,
}

/// Opens a pull request on the code host (GitHub and friends).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CreatePullRequest: Send + Sync {
    async fn execute<'a>(&self, input: CreatePullRequestInput<'a>) -> GitResult<PullRequest>;
}
