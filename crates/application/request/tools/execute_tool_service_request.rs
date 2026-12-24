use crate::services::ToolContext;
use cyrano_domain::entities::ToolCallId;
use serde_json::Value;

/// A tool call to run.
#[derive(Debug, Clone, Copy)]
pub struct ExecuteToolServiceRequest<'a> {
    pub id: ToolCallId,
    pub context: ToolContext<'a>,
    pub name: &'a str,
    pub input: &'a Value,
}
