use cyrano_domain::entities::FilePatch;

/// What [`GetStashUseCase`](crate::use_cases::git::GetStashUseCase) gives back.
pub struct GetStashUseCaseResponse {
    /// What it changes, file by file.
    pub files: Vec<FilePatch>,
}
