use crate::request::GitTarget;

#[derive(Debug, Clone)]
pub struct SaveFileUseCaseRequest {
    pub target: GitTarget,
    pub path: String,
    pub content: String,
}
