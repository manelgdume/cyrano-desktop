use crate::value_objects::Effort;

/// What [`ClampEffortService`](crate::services::ClampEffortService) gives back.
pub struct ClampEffortServiceResponse {
    pub effort: Effort,
}
