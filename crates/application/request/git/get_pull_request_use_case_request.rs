use crate::request::GitTarget;

/// What [`GetPullRequestUseCase`](crate::use_cases::git::GetPullRequestUseCase) takes.
pub struct GetPullRequestUseCaseRequest {
    pub target: GitTarget,
}
