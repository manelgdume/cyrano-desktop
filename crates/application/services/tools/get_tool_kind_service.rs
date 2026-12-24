use crate::request::GetToolKindServiceRequest;
use crate::response::GetToolKindServiceResponse;
use cyrano_domain::value_objects::{BuiltinTool, ToolKind};

/// The kind of a tool, by name: what the permission policy and the ToolCard go by. Unknown
/// names are external (MCP) tools.
#[derive(Debug, Default, Clone, Copy)]
pub struct GetToolKindService;

impl GetToolKindService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: GetToolKindServiceRequest<'_>) -> GetToolKindServiceResponse {
        let GetToolKindServiceRequest { name } = request;
        GetToolKindServiceResponse {
            kind: BuiltinTool::parse(name).map_or(ToolKind::Mcp, BuiltinTool::kind),
        }
    }
}

#[cfg(test)]
#[path = "get_tool_kind_service_tests.rs"]
mod tests;
