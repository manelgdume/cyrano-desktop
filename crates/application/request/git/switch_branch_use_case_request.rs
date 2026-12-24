use cyrano_domain::entities::ProjectId;

/// What [`SwitchBranchUseCase`](crate::use_cases::git::SwitchBranchUseCase) takes.
#[derive(Debug, Clone)]
pub struct SwitchBranchUseCaseRequest {
    pub project_id: ProjectId,
    /// A local branch, or a remote-tracking one (`origin/x`) to work on as `x`.
    pub branch: String,
    /// Create it from the current commit, or from `start`.
    pub create: bool,
    /// Branch or tag a new branch starts from.
    pub start: Option<String>,
}
