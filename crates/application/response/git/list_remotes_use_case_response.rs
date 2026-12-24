use cyrano_domain::entities::Remote;

/// What [`ListRemotesUseCase`](crate::use_cases::git::ListRemotesUseCase) gives back.
pub struct ListRemotesUseCaseResponse {
    pub remotes: Vec<Remote>,
}
