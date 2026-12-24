/// Input of [`create_pull_request_command`](crate::commands::git::create_pull_request_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreatePullRequestCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub title: String,
    pub body: String,
}
