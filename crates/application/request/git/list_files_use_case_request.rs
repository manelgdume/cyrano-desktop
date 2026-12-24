use crate::request::GitTarget;

/// What [`ListFilesUseCase`](crate::use_cases::git::ListFilesUseCase) takes.
pub struct ListFilesUseCaseRequest {
    pub target: GitTarget,
}
