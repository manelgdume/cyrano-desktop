/// Input of [`start_agent_session_command`](crate::commands::sessions::start_agent_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StartAgentSessionCommandRequest {
    pub project_id: String,
    /// `None`: a default title until the first message.
    pub title: Option<String>,
    /// Branch the worktree starts from; `None`: the project's checked-out branch.
    pub base_branch: Option<String>,
}
