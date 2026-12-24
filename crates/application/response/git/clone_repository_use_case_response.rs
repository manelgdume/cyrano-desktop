/// What [`CloneRepositoryUseCase`](crate::use_cases::git::CloneRepositoryUseCase) gives back.
pub struct CloneRepositoryUseCaseResponse {
    /// The new folder.
    pub path: String,
}
