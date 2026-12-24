/// What [`ListFilesUseCase`](crate::use_cases::git::ListFilesUseCase) gives back.
pub struct ListFilesUseCaseResponse {
    pub files: Vec<String>,
}
