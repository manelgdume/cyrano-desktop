use crate::request::GitTarget;

/// What [`ListStashesUseCase`](crate::use_cases::git::ListStashesUseCase) takes.
#[derive(Debug, Clone)]
pub struct ListStashesUseCaseRequest {
    pub target: GitTarget,
}
