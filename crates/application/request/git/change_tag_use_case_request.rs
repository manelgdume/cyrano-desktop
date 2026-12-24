use crate::request::GitTarget;
use cyrano_domain::value_objects::TagAction;

/// What [`ChangeTagUseCase`](crate::use_cases::git::ChangeTagUseCase) takes.
#[derive(Debug, Clone)]
pub struct ChangeTagUseCaseRequest {
    pub target: GitTarget,
    pub action: TagAction,
}
