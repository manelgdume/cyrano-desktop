use cyrano_domain::entities::{RepoStatus, Stash};

/// What [`ChangeStashUseCase`](crate::use_cases::git::ChangeStashUseCase) gives back.
pub struct ChangeStashUseCaseResponse {
    pub status: RepoStatus,
    /// The stashes left, newest first.
    pub stashes: Vec<Stash>,
}
