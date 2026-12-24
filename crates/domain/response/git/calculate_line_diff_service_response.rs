use crate::entities::FileDiff;

/// What [`CalculateLineDiffService`](crate::services::CalculateLineDiffService) gives back.
pub struct CalculateLineDiffServiceResponse {
    pub diff: FileDiff,
}
