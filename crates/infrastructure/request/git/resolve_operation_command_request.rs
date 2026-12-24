use crate::request::OperationActionRequest;

/// Input of [`resolve_operation_command`](crate::commands::git::resolve_operation_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResolveOperationCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: OperationActionRequest,
}
