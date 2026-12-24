use crate::request::GitTarget;

/// What [`GetWorkdirUseCase`](crate::use_cases::git::GetWorkdirUseCase) takes.
pub struct GetWorkdirUseCaseRequest {
    pub target: GitTarget,
}
