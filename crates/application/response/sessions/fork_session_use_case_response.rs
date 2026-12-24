use cyrano_domain::entities::Session;

/// What [`ForkSessionUseCase`](crate::use_cases::sessions::ForkSessionUseCase) gives back.
pub struct ForkSessionUseCaseResponse {
    pub session: Session,
    /// The prompt the fork was made before, to edit and send in the new session.
    pub prompt: Option<String>,
    /// `true` when the new worktree got the source's files; `false` when there was no
    /// checkpoint or no worktree (the fork then shares the project folder).
    pub files_copied: bool,
}
