use crate::request::GitTarget;

#[derive(Debug, Clone)]
pub struct CreatePullRequestUseCaseRequest {
    pub target: GitTarget,
    pub title: String,
    pub body: String,
}
