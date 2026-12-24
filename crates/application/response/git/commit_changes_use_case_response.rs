use cyrano_domain::entities::Commit;

/// What [`CommitChangesUseCase`](crate::use_cases::git::CommitChangesUseCase) gives back.
pub struct CommitChangesUseCaseResponse {
    pub commit: Commit,
    /// Why the push after the commit failed; the commit stays.
    pub push_error: Option<String>,
}
