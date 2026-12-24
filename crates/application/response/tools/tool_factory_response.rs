use cyrano_domain::ports::RunTool;
use std::sync::Arc;

/// What [`ToolFactory`](crate::factories::ToolFactory) gives back.
pub struct ToolFactoryResponse {
    /// `None` when no built-in tool has that name (it may be a plugin's).
    pub tool: Option<Arc<dyn RunTool>>,
}
