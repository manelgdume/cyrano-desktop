use crate::request::GitTarget;
use cyrano_domain::value_objects::StashAction;

/// What [`ChangeStashUseCase`](crate::use_cases::git::ChangeStashUseCase) takes.
#[derive(Debug, Clone)]
pub struct ChangeStashUseCaseRequest {
    pub target: GitTarget,
    pub action: StashAction,
}
