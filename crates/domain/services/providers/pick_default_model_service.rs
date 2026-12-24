//! The model a session uses when it has not picked one.

use crate::request::PickDefaultModelServiceRequest;
use crate::response::PickDefaultModelServiceResponse;

/// Preferred defaults, best first, when the user has not picked one.
const PREFERRED: [&str; 2] = ["anthropic/claude-opus-5-5", "anthropic/claude-sonnet-5-5"];

#[derive(Debug, Default, Clone, Copy)]
pub struct PickDefaultModelService;

impl PickDefaultModelService {
    pub fn new() -> Self {
        Self
    }

    /// The configured default if still available, else a preferred one, else the first.
    pub fn execute(&self, input: PickDefaultModelServiceRequest<'_>) -> PickDefaultModelServiceResponse {
        let PickDefaultModelServiceRequest {
            configured,
            available,
        } = input;
        if let Some(configured) = configured {
            if available.iter().any(|model| &model.model == configured) {
                return PickDefaultModelServiceResponse {
                    model: Some(configured.clone()),
                };
            }
        }
        PickDefaultModelServiceResponse {
            model: PREFERRED
                .iter()
                .find_map(|key| available.iter().find(|model| model.model.key() == *key))
                .or_else(|| available.first())
                .map(|model| model.model.clone()),
        }
    }
}

#[cfg(test)]
#[path = "pick_default_model_service_tests.rs"]
mod tests;
