use cyrano_domain::entities::PullRequest;

/// What [`CreatePullRequestUseCase`](crate::use_cases::git::CreatePullRequestUseCase) gives back.
pub struct CreatePullRequestUseCaseResponse {
    pub pull_request: PullRequest,
}
