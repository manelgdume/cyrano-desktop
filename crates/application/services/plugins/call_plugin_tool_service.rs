use async_trait::async_trait;
use cyrano_domain::entities::{NewAttachment, ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{CallExternalTool, CallMcpTool, CallMcpToolInput};
use cyrano_domain::repositories::McpToolRouteRepository;
use std::sync::Arc;

/// Prefix of every tool name that belongs to a plugin's MCP server.
pub(super) const PREFIX: &str = "mcp__";

/// What [`CallPluginToolService`] needs.
pub struct CallPluginToolServiceDeps {
    pub call_mcp: Arc<dyn CallMcpTool>,
    pub routes: Arc<dyn McpToolRouteRepository>,
}

/// Runs a tool of a plugin's MCP server.
pub struct CallPluginToolService {
    deps: CallPluginToolServiceDeps,
}

impl CallPluginToolService {
    pub fn new(deps: CallPluginToolServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl CallExternalTool for CallPluginToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Option<ToolOutcome> {
        let name = call.name;
        if !name.starts_with(PREFIX) {
            return None;
        }
        let Ok(Some(route)) = self.deps.routes.get(name).await else {
            return Some(ToolOutcome::error(format!(
                "The MCP tool `{name}` is not available (plugin disabled or disconnected)."
            )));
        };
        let result = self
            .deps
            .call_mcp
            .execute(CallMcpToolInput {
                id: route.plugin_id,
                tool: &route.tool,
                arguments: call.input.clone(),
            })
            .await;
        Some(match result {
            Ok(output) => ToolOutcome {
                content: output.content,
                is_error: output.is_error,
                meta: serde_json::json!({ "mcp_tool": route.tool }),
                ends_turn: None,
                images: output
                    .images
                    .into_iter()
                    .map(|data| NewAttachment {
                        name: route.tool.clone(),
                        data,
                    })
                    .collect(),
            },
            Err(error) => ToolOutcome::error(format!("MCP call failed: {error}")),
        })
    }
}

#[cfg(test)]
#[path = "call_plugin_tool_service_tests.rs"]
mod tests;
