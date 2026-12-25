use crate::request::GitTarget;

/// What [`ListBranchFilesUseCase`](crate::use_cases::git::ListBranchFilesUseCase) takes.
pub struct ListBranchFilesUseCaseRequest {
    pub target: GitTarget,
    pub branch: String,
}
