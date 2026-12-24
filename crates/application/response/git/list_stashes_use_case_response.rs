use cyrano_domain::entities::Stash;

/// What [`ListStashesUseCase`](crate::use_cases::git::ListStashesUseCase) gives back.
pub struct ListStashesUseCaseResponse {
    /// Newest first; empty outside a git repository.
    pub stashes: Vec<Stash>,
}
