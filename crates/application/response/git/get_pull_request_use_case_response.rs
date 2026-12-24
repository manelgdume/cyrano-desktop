use cyrano_domain::entities::PullRequest;

/// What [`GetPullRequestUseCase`](crate::use_cases::git::GetPullRequestUseCase) gives back.
pub struct GetPullRequestUseCaseResponse {
    pub pull_request: Option<PullRequest>,
}
