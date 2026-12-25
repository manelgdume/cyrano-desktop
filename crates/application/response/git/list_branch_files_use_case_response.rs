/// What [`ListBranchFilesUseCase`](crate::use_cases::git::ListBranchFilesUseCase) gives back.
pub struct ListBranchFilesUseCaseResponse {
    pub files: Vec<String>,
}
