//! A workspace path relative to its root, for display (`src/main.rs`).

use crate::request::{GetRelativePathServiceRequest, ResolvePathServiceRequest};
use crate::response::GetRelativePathServiceResponse;
use crate::services::ResolvePathService;

#[derive(Debug, Default, Clone, Copy)]
pub struct GetRelativePathService;

impl GetRelativePathService {
    pub fn new() -> Self {
        Self
    }

    /// `.` for the root itself; the path as given (with `/` separators) when it is outside.
    pub fn execute(&self, input: GetRelativePathServiceRequest<'_>) -> GetRelativePathServiceResponse {
        let GetRelativePathServiceRequest { root, path } = input;
        let resolve = ResolvePathService::new();
        match resolve.execute(ResolvePathServiceRequest { root, path }) {
            Ok(absolute) => {
                let base = resolve
                    .execute(ResolvePathServiceRequest { root, path: "." })
                    .map(|relative| relative.path)
                    .unwrap_or_default();
                GetRelativePathServiceResponse {
                    path: absolute
                        .path
                        .strip_prefix(&base)
                        .map(|relative| relative.trim_start_matches('/'))
                        .filter(|relative| !relative.is_empty())
                        .unwrap_or(".")
                        .to_string(),
                }
            }
            Err(_) => GetRelativePathServiceResponse {
                path: path.replace('\\', "/"),
            },
        }
    }
}

#[cfg(test)]
#[path = "get_relative_path_service_tests.rs"]
mod tests;
