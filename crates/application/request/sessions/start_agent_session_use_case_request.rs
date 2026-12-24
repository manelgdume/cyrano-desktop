use cyrano_domain::entities::ProjectId;

#[derive(Debug, Clone)]
pub struct StartAgentSessionUseCaseRequest {
    pub project_id: ProjectId,
    pub title: Option<String>,
    /// Branch the worktree starts from; `None`: the project's checked-out branch.
    pub base_branch: Option<String>,
}
