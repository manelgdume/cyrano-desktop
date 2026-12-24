use crate::request::GitTarget;

#[derive(Debug, Clone, Copy)]
pub struct GetGraphUseCaseRequest {
    pub target: GitTarget,
    /// Clamped to 1..=500.
    pub limit: usize,
}
