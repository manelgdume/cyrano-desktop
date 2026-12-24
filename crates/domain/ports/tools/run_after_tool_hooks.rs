use crate::entities::FinishedToolCall;
use async_trait::async_trait;

/// Runs after a tool call (plugin hooks).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RunAfterToolHooks: Send + Sync {
    async fn execute<'a>(&self, call: FinishedToolCall<'a>);
}
