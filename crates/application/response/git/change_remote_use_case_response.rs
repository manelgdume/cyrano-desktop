use cyrano_domain::entities::Remote;

/// What [`ChangeRemoteUseCase`](crate::use_cases::git::ChangeRemoteUseCase) gives back.
pub struct ChangeRemoteUseCaseResponse {
    /// The remotes left.
    pub remotes: Vec<Remote>,
    /// Why fetching from a new remote failed; it is added anyway.
    pub fetch_error: Option<String>,
}
