//! Unified diff text, as `git diff` would print it.

use crate::request::BuildUnifiedDiffServiceRequest;
use crate::response::BuildUnifiedDiffServiceResponse;
use similar::TextDiff;

#[derive(Debug, Default, Clone, Copy)]
pub struct BuildUnifiedDiffService;

impl BuildUnifiedDiffService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: BuildUnifiedDiffServiceRequest<'_>) -> BuildUnifiedDiffServiceResponse {
        BuildUnifiedDiffServiceResponse {
            diff: TextDiff::from_lines(input.old, input.new)
                .unified_diff()
                .context_radius(3)
                .header(&format!("a/{}", input.path), &format!("b/{}", input.path))
                .to_string(),
        }
    }
}

#[cfg(test)]
#[path = "build_unified_diff_service_tests.rs"]
mod tests;
