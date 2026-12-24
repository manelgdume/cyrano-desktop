use cyrano_domain::entities::GitRecord;

/// What [`ListGitOutputUseCase`](crate::use_cases::git::ListGitOutputUseCase) gives back.
pub struct ListGitOutputUseCaseResponse {
    /// Oldest first.
    pub records: Vec<GitRecord>,
}
