//! How full the context window is, as a percentage.

use crate::request::CalculateContextPercentServiceRequest;
use crate::response::CalculateContextPercentServiceResponse;
#[derive(Debug, Default, Clone, Copy)]
pub struct CalculateContextPercentService;

impl CalculateContextPercentService {
    pub fn new() -> Self {
        Self
    }

    /// Capped at 100; 0 when the window is unknown.
    pub fn execute(
        &self,
        input: CalculateContextPercentServiceRequest,
    ) -> CalculateContextPercentServiceResponse {
        if input.window == 0 {
            return CalculateContextPercentServiceResponse { percent: 0 };
        }
        CalculateContextPercentServiceResponse {
            percent: (input.tokens.saturating_mul(100) / input.window).min(100) as u8,
        }
    }
}

#[cfg(test)]
#[path = "calculate_context_percent_service_tests.rs"]
mod tests;
