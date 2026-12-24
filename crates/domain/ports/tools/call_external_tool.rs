use crate::entities::{ToolInvocation, ToolOutcome};
use async_trait::async_trait;

/// Runs an external tool. `None` when the tool is not an external one.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CallExternalTool: Send + Sync {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Option<ToolOutcome>;
}
