use cyrano_domain::entities::{SessionId, Worktree};

/// A worktree, and the session whose agent works in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoWorktree {
    pub worktree: Worktree,
    pub session_id: Option<SessionId>,
}
