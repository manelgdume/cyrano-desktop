//! Derives a project's display name from its folder.

use crate::request::DeriveProjectNameServiceRequest;
use crate::response::DeriveProjectNameServiceResponse;
#[derive(Debug, Default, Clone, Copy)]
pub struct DeriveProjectNameService;

impl DeriveProjectNameService {
    pub fn new() -> Self {
        Self
    }

    /// Last path component, accepting `/` and `\` separators and trailing separators.
    /// `C:\code\cyrano-api\` → `cyrano-api`. Falls back to the whole path.
    pub fn execute(&self, request: DeriveProjectNameServiceRequest<'_>) -> DeriveProjectNameServiceResponse {
        let DeriveProjectNameServiceRequest { path } = request;
        DeriveProjectNameServiceResponse {
            name: path
                .trim()
                .trim_end_matches(['/', '\\'])
                .rsplit(['/', '\\'])
                .next()
                .filter(|name| !name.is_empty() && !name.ends_with(':'))
                .unwrap_or(path.trim())
                .to_string(),
        }
    }
}

#[cfg(test)]
#[path = "derive_project_name_service_tests.rs"]
mod tests;
