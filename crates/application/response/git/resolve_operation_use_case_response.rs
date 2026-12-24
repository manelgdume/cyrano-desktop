use cyrano_domain::entities::RepoStatus;

/// What [`ResolveOperationUseCase`](crate::use_cases::git::ResolveOperationUseCase) gives back.
pub struct ResolveOperationUseCaseResponse {
    pub status: RepoStatus,
}
