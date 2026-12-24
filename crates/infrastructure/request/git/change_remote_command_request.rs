use crate::request::RemoteActionRequest;

/// Input of [`change_remote_command`](crate::commands::git::change_remote_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeRemoteCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: RemoteActionRequest,
}
