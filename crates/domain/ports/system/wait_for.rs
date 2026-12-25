use async_trait::async_trait;
use std::time::Duration;

/// Completes after this long.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait WaitFor: Send + Sync {
    async fn execute(&self, duration: Duration);
}
