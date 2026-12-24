use cyrano_domain::entities::ProjectId;
use cyrano_domain::entities::SessionId;

#[derive(Debug, Clone, Copy)]
pub struct OpenTerminalUseCaseRequest {
    pub project_id: ProjectId,
    /// Open in this agent session's worktree.
    pub in_session: Option<SessionId>,
    pub cols: u16,
    pub rows: u16,
}
