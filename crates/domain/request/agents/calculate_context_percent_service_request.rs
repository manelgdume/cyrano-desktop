#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalculateContextPercentServiceRequest {
    pub tokens: u64,
    pub window: u64,
}
