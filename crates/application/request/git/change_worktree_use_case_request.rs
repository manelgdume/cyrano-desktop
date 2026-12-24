use crate::request::GitTarget;
use cyrano_domain::value_objects::WorktreeAction;

/// What [`ChangeWorktreeUseCase`](crate::use_cases::git::ChangeWorktreeUseCase) takes.
#[derive(Debug, Clone)]
pub struct ChangeWorktreeUseCaseRequest {
    pub target: GitTarget,
    pub action: WorktreeAction,
}
