//! Canonical form of a folder path, used to detect the same folder added twice.

use crate::request::NormalizePathServiceRequest;
use crate::response::NormalizePathServiceResponse;
#[derive(Debug, Default, Clone, Copy)]
pub struct NormalizePathService;

impl NormalizePathService {
    pub fn new() -> Self {
        Self
    }

    /// `/` separators and no trailing separator; for comparing, also lower case for Windows
    /// paths.
    pub fn execute(&self, request: NormalizePathServiceRequest<'_>) -> NormalizePathServiceResponse {
        let NormalizePathServiceRequest { path } = request;
        let display = path.trim().replace('\\', "/").trim_end_matches('/').to_string();
        // Windows paths are case-insensitive.
        let windows = display.len() >= 2 && display.as_bytes()[1] == b':';
        NormalizePathServiceResponse {
            path: if windows {
                display.to_lowercase()
            } else {
                display.clone()
            },
            display,
        }
    }
}

#[cfg(test)]
#[path = "normalize_path_service_tests.rs"]
mod tests;
