/// What [`CloneRepositoryUseCase`](crate::use_cases::git::CloneRepositoryUseCase) takes.
#[derive(Debug, Clone)]
pub struct CloneRepositoryUseCaseRequest {
    /// A URL, `user@host:path`, or a folder.
    pub url: String,
    /// The existing folder it is cloned inside of.
    pub parent: String,
}
