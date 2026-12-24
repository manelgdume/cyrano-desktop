use cyrano_domain::entities::TerminalState;
use serde::Serialize;

/// A terminal tab.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TerminalResponse {
    pub id: String,
    pub project_id: String,
    pub title: String,
    /// Branch of the agent whose worktree it is in.
    pub branch: Option<String>,
    pub cwd: String,
    /// Whether its shell is running.
    pub is_open: bool,
}

impl From<TerminalState> for TerminalResponse {
    fn from(state: TerminalState) -> Self {
        let TerminalState { terminal, is_open } = state;
        Self {
            id: terminal.id.to_string(),
            project_id: terminal.project_id.to_string(),
            title: terminal.title,
            branch: terminal.branch,
            cwd: terminal.cwd,
            is_open,
        }
    }
}
