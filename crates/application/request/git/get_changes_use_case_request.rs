use crate::request::GitTarget;

/// What [`GetChangesUseCase`](crate::use_cases::git::GetChangesUseCase) takes.
pub struct GetChangesUseCaseRequest {
    pub target: GitTarget,
}
