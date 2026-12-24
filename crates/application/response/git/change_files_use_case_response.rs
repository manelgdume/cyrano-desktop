use cyrano_domain::entities::RepoStatus;

/// What [`ChangeFilesUseCase`](crate::use_cases::git::ChangeFilesUseCase) gives back.
pub struct ChangeFilesUseCaseResponse {
    pub status: RepoStatus,
}
