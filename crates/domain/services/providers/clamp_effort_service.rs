//! Fits a wanted reasoning level to the ones a model accepts.

use crate::request::ClampEffortServiceRequest;
use crate::response::ClampEffortServiceResponse;

#[derive(Debug, Default, Clone, Copy)]
pub struct ClampEffortService;

impl ClampEffortService {
    pub fn new() -> Self {
        Self
    }

    /// The wanted level when accepted, else the highest accepted level below it, else the
    /// lowest one. Unchanged when the model has no levels.
    pub fn execute(&self, input: ClampEffortServiceRequest<'_>) -> ClampEffortServiceResponse {
        let ClampEffortServiceRequest { wanted, supported } = input;
        if supported.is_empty() || supported.contains(&wanted) {
            return ClampEffortServiceResponse { effort: wanted };
        }
        ClampEffortServiceResponse {
            effort: supported
                .iter()
                .copied()
                .filter(|effort| effort.rank() < wanted.rank())
                .max_by_key(|effort| effort.rank())
                .unwrap_or(supported[0]),
        }
    }
}

#[cfg(test)]
#[path = "clamp_effort_service_tests.rs"]
mod tests;
