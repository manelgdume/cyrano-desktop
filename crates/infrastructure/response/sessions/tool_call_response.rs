use crate::response::{rfc3339, ToolCallStatusResponse};
use cyrano_domain::entities::ToolCall;
use cyrano_domain::value_objects::ToolCallStatus;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolCallResponse {
    pub id: String,
    pub session_id: String,
    pub tool_use_id: String,
    pub name: String,
    /// read, list, search, edit, write, bash, memory, mcp, finish
    pub kind: String,
    pub input: Value,
    pub output: Option<String>,
    pub status: ToolCallStatusResponse,
    /// Tool-specific details, e.g. `{added, removed, hunks}` for edits.
    pub meta: Value,
    pub started_at: String,
    pub finished_at: Option<String>,
}

impl From<ToolCall> for ToolCallResponse {
    fn from(call: ToolCall) -> Self {
        Self {
            id: call.id.to_string(),
            session_id: call.session_id.to_string(),
            tool_use_id: call.tool_use_id,
            name: call.name,
            kind: call.kind.as_str().into(),
            input: call.input,
            output: call.output,
            status: match call.status {
                ToolCallStatus::Pending => ToolCallStatusResponse::Pending,
                ToolCallStatus::AwaitingPermission => ToolCallStatusResponse::AwaitingPermission,
                ToolCallStatus::Running => ToolCallStatusResponse::Running,
                ToolCallStatus::Done => ToolCallStatusResponse::Done,
                ToolCallStatus::Error => ToolCallStatusResponse::Error,
                ToolCallStatus::Denied => ToolCallStatusResponse::Denied,
            },
            meta: call.meta,
            started_at: rfc3339(call.started_at),
            finished_at: call.finished_at.map(rfc3339),
        }
    }
}
