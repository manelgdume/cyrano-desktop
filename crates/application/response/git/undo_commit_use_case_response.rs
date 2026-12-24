use cyrano_domain::entities::RepoStatus;

/// What [`UndoCommitUseCase`](crate::use_cases::git::UndoCommitUseCase) gives back.
pub struct UndoCommitUseCaseResponse {
    /// Message of the commit taken back.
    pub message: String,
    pub status: RepoStatus,
}
