use cyrano_domain::entities::RepoStatus;

/// What [`SwitchBranchUseCase`](crate::use_cases::git::SwitchBranchUseCase) gives back.
pub struct SwitchBranchUseCaseResponse {
    pub status: RepoStatus,
}
