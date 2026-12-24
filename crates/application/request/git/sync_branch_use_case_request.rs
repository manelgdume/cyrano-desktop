use crate::request::GitTarget;
use cyrano_domain::value_objects::SyncAction;

/// What [`SyncBranchUseCase`](crate::use_cases::git::SyncBranchUseCase) takes.
pub struct SyncBranchUseCaseRequest {
    pub target: GitTarget,
    pub action: SyncAction,
}
