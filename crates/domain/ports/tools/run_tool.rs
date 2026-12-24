use crate::entities::{ToolInvocation, ToolOutcome};
use async_trait::async_trait;

/// One built-in tool. `Err` holds the message the model gets back.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RunTool: Send + Sync {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String>;
}
