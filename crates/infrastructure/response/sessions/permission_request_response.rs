use cyrano_domain::entities::PermissionRequest;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestResponse {
    pub id: String,
    pub session_id: String,
    /// Title of the subagent that asks; `null` when it is the session's own agent.
    pub subagent: Option<String>,
    pub tool_call_id: String,
    pub tool: String,
    pub kind: String,
    pub summary: String,
    pub input: Value,
    /// What "Always allow in this project" would allow.
    pub rule_pattern: Option<String>,
}

impl From<PermissionRequest> for PermissionRequestResponse {
    fn from(permission_request: PermissionRequest) -> Self {
        Self {
            id: permission_request.id.to_string(),
            session_id: permission_request.session_id.to_string(),
            subagent: permission_request.subagent,
            tool_call_id: permission_request.tool_call_id.to_string(),
            tool: permission_request.tool,
            kind: permission_request.kind.as_str().into(),
            summary: permission_request.summary,
            input: permission_request.input,
            rule_pattern: permission_request.rule_pattern,
        }
    }
}
