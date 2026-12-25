use crate::request::GitTarget;

/// What [`GetBranchFileUseCase`](crate::use_cases::git::GetBranchFileUseCase) takes.
pub struct GetBranchFileUseCaseRequest {
    pub target: GitTarget,
    pub branch: String,
    pub path: String,
}
