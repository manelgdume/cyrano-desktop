use cyrano_domain::entities::RepoStatus;

/// What [`GetChangesUseCase`](crate::use_cases::git::GetChangesUseCase) gives back.
pub struct GetChangesUseCaseResponse {
    pub status: Option<RepoStatus>,
}
