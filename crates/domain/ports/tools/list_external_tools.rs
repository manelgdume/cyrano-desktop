use crate::entities::ToolSpec;
use async_trait::async_trait;

/// Tools that come from outside the app (MCP servers of enabled plugins).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListExternalTools: Send + Sync {
    async fn execute(&self) -> Vec<ToolSpec>;
}
