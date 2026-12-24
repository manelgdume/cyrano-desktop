use cyrano_domain::entities::Branch;

/// What [`ListBranchesUseCase`](crate::use_cases::git::ListBranchesUseCase) gives back.
pub struct ListBranchesUseCaseResponse {
    /// Empty when the project is not a git repository.
    pub branches: Vec<Branch>,
}
