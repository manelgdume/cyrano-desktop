use crate::entities::{PermissionRequestId, SessionId, ToolCallId};
use crate::value_objects::ToolKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A tool call waiting on the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PermissionRequest {
    pub id: PermissionRequestId,
    /// Where the user is asked: for a subagent, the session it works for.
    pub session_id: SessionId,
    /// Title of the subagent that asks; `None` when it is the session's own agent.
    pub subagent: Option<String>,
    pub tool_call_id: ToolCallId,
    pub tool: String,
    pub kind: ToolKind,
    /// One line for the card: the command, or the path being edited.
    pub summary: String,
    pub input: Value,
    /// Pattern an "Always allow" would store.
    pub rule_pattern: Option<String>,
}
