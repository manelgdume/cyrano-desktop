use crate::request::GitTarget;

/// What [`ListWorktreesUseCase`](crate::use_cases::git::ListWorktreesUseCase) takes.
#[derive(Debug, Clone)]
pub struct ListWorktreesUseCaseRequest {
    pub target: GitTarget,
}
