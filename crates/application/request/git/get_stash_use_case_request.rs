use crate::request::GitTarget;

/// What [`GetStashUseCase`](crate::use_cases::git::GetStashUseCase) takes.
#[derive(Debug, Clone)]
pub struct GetStashUseCaseRequest {
    pub target: GitTarget,
    /// The stash's commit.
    pub id: String,
}
