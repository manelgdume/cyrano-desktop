use cyrano_domain::entities::{ProjectId, SessionId};

/// What git runs on: a session's worktree, or the project folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GitTarget {
    pub project_id: ProjectId,
    pub session_id: Option<SessionId>,
}
