use crate::request::GitTarget;
use cyrano_domain::value_objects::RemoteAction;

/// What [`ChangeRemoteUseCase`](crate::use_cases::git::ChangeRemoteUseCase) takes.
#[derive(Debug, Clone)]
pub struct ChangeRemoteUseCaseRequest {
    pub target: GitTarget,
    pub action: RemoteAction,
}
