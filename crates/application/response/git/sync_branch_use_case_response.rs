use cyrano_domain::entities::RepoStatus;

/// What [`SyncBranchUseCase`](crate::use_cases::git::SyncBranchUseCase) gives back.
pub struct SyncBranchUseCaseResponse {
    pub status: RepoStatus,
}
