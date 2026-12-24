use crate::entities::ToolInvocation;
use async_trait::async_trait;

/// Runs before a tool call (plugin hooks). An error blocks the call and is shown to the model.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RunBeforeToolHooks: Send + Sync {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<(), String>;
}
