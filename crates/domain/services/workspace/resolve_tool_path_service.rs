use crate::request::{
    GetRelativePathServiceRequest, ResolvePathServiceRequest, ResolveToolPathServiceRequest,
};
use crate::response::ResolveToolPathServiceResponse;
use crate::services::{GetRelativePathService, ResolvePathService};

/// A tool's path argument, absolute (inside the workspace) and relative to it.
#[derive(Debug, Default, Clone, Copy)]
pub struct ResolveToolPathService;

impl ResolveToolPathService {
    pub fn new() -> Self {
        Self
    }

    /// `Err` holds the message the model gets back.
    pub fn execute(
        &self,
        input: ResolveToolPathServiceRequest<'_>,
    ) -> Result<ResolveToolPathServiceResponse, String> {
        let ResolveToolPathServiceRequest { root, path } = input;
        let absolute = ResolvePathService::new()
            .execute(ResolvePathServiceRequest { root, path })
            .map_err(|e| e.to_string())?
            .path;
        let relative = GetRelativePathService::new()
            .execute(GetRelativePathServiceRequest {
                root,
                path: &absolute,
            })
            .path;
        Ok(ResolveToolPathServiceResponse { absolute, relative })
    }
}

#[cfg(test)]
#[path = "resolve_tool_path_service_tests.rs"]
mod tests;
