use cyrano_domain::entities::RepoStatus;

/// What [`ChangeBranchUseCase`](crate::use_cases::git::ChangeBranchUseCase) gives back.
pub struct ChangeBranchUseCaseResponse {
    pub status: RepoStatus,
    /// The branch was not deleted: it has commits that are nowhere else.
    pub kept: bool,
}
