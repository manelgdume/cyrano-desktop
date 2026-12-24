use crate::request::PermissionDecisionRequest;

/// Input of [`resolve_permission_command`](crate::commands::sessions::resolve_permission_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResolvePermissionCommandRequest {
    pub request_id: String,
    pub decision: PermissionDecisionRequest,
}
