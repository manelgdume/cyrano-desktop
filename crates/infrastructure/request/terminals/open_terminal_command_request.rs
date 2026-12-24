/// Input of [`open_terminal_command`](crate::commands::terminals::open_terminal_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenTerminalCommandRequest {
    pub project_id: String,
    /// Opens in that session's worktree instead of the project root.
    pub in_session: Option<String>,
    pub cols: u16,
    pub rows: u16,
}
