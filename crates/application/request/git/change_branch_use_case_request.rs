use crate::request::GitTarget;
use cyrano_domain::value_objects::BranchAction;

/// What [`ChangeBranchUseCase`](crate::use_cases::git::ChangeBranchUseCase) takes.
#[derive(Debug, Clone)]
pub struct ChangeBranchUseCaseRequest {
    pub target: GitTarget,
    pub action: BranchAction,
}
