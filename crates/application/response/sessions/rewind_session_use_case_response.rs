use cyrano_domain::entities::Session;

/// What [`RewindSessionUseCase`](crate::use_cases::sessions::RewindSessionUseCase) gives back.
pub struct RewindSessionUseCaseResponse {
    pub session: Session,
    /// The dropped prompt's text, to edit and send again.
    pub prompt: String,
    /// `false` when the files had no checkpoint (not a git project, or older history).
    pub files_restored: bool,
}
