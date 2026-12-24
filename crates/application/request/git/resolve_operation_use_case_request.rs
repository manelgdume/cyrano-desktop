use crate::request::GitTarget;
use cyrano_domain::value_objects::OperationAction;

/// What [`ResolveOperationUseCase`](crate::use_cases::git::ResolveOperationUseCase) takes.
#[derive(Debug, Clone)]
pub struct ResolveOperationUseCaseRequest {
    pub target: GitTarget,
    pub action: OperationAction,
}
