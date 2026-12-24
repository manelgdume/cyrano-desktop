use crate::request::GitTarget;

#[derive(Debug, Clone)]
pub struct GetFileViewUseCaseRequest {
    pub target: GitTarget,
    pub path: String,
}
