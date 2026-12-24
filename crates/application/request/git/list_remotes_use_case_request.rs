use crate::request::GitTarget;

/// What [`ListRemotesUseCase`](crate::use_cases::git::ListRemotesUseCase) takes.
#[derive(Debug, Clone)]
pub struct ListRemotesUseCaseRequest {
    pub target: GitTarget,
}
