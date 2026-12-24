use super::call_plugin_tool_service::PREFIX;
use crate::request::ConnectPluginServerServiceRequest;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ConnectPluginServerService, ListActivePluginsService};
use async_trait::async_trait;
use cyrano_domain::entities::{McpToolRoute, Plugin, ToolSpec};
use cyrano_domain::ports::ListExternalTools;
use cyrano_domain::repositories::McpToolRouteRepository;
use cyrano_domain::value_objects::PluginKind;
use cyrano_shared::errors::OrLog;
use std::sync::Arc;

/// What [`ListPluginToolSpecsService`] needs.
pub struct ListPluginToolSpecsServiceDeps {
    pub active: Arc<ListActivePluginsService>,
    pub connect: Arc<ConnectPluginServerService>,
    pub routes: Arc<dyn McpToolRouteRepository>,
}

/// The tools of the MCP servers that are on, named `mcp__<plugin>__<tool>`. Connects the
/// servers on first use and remembers which plugin each name belongs to.
pub struct ListPluginToolSpecsService {
    deps: ListPluginToolSpecsServiceDeps,
}

impl ListPluginToolSpecsService {
    pub fn new(deps: ListPluginToolSpecsServiceDeps) -> Self {
        Self { deps }
    }

    fn tool_name(plugin: &Plugin, tool: &str) -> String {
        let clean: String = tool
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        let mut name = format!("{PREFIX}{}__{clean}", plugin.slug());
        name.truncate(64);
        name
    }
}

#[async_trait]
impl ListExternalTools for ListPluginToolSpecsService {
    async fn execute(&self) -> Vec<ToolSpec> {
        let Ok(active) = self.deps.active.execute().await else {
            return vec![];
        };
        let mut specs = Vec::new();
        for plugin in active
            .plugins
            .iter()
            .filter(|plugin| plugin.kind() == PluginKind::Mcp)
        {
            let state = self
                .deps
                .connect
                .execute(ConnectPluginServerServiceRequest { plugin })
                .await;
            for tool in state.state.tools {
                let name = Self::tool_name(plugin, &tool.name);
                self.deps
                    .routes
                    .save(&McpToolRoute {
                        name: name.clone(),
                        plugin_id: plugin.id,
                        tool: tool.name.clone(),
                    })
                    .await
                    .or_log("keep the route of a plugin tool");
                specs.push(ToolSpec {
                    name,
                    description: format!("[{}] {}", plugin.name, tool.description),
                    input_schema: tool.input_schema,
                });
            }
        }
        specs
    }
}

#[cfg(test)]
#[path = "list_plugin_tool_specs_service_tests.rs"]
mod tests;
