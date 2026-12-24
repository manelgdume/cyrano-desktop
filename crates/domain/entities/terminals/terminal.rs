use crate::entities::{ProjectId, TerminalId};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// A terminal tab: a shell in the project folder or in an agent's worktree. It is kept when its
/// shell exits, to open another one in the same place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terminal {
    pub id: TerminalId,
    pub project_id: ProjectId,
    pub title: String,
    /// Branch of the agent whose worktree it is in.
    pub branch: Option<String>,
    /// Folder its shell starts in.
    pub cwd: String,
    pub created_at: OffsetDateTime,
}
