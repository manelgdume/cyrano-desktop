use async_trait::async_trait;
use cyrano_domain::entities::{McpToolRoute, PluginId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::McpToolRouteRepository;
use std::collections::HashMap;
use std::sync::Mutex;

/// Which plugin each `mcp__…` tool name belongs to.
#[derive(Default)]
pub struct InMemoryMcpToolRouteRepository {
    routes: Mutex<HashMap<String, McpToolRoute>>,
}

impl InMemoryMcpToolRouteRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl McpToolRouteRepository for InMemoryMcpToolRouteRepository {
    async fn save(&self, route: &McpToolRoute) -> StorageResult<()> {
        self.routes
            .lock()
            .unwrap()
            .insert(route.name.clone(), route.clone());
        Ok(())
    }

    async fn get(&self, name: &str) -> StorageResult<Option<McpToolRoute>> {
        Ok(self.routes.lock().unwrap().get(name).cloned())
    }

    async fn delete_by_plugin(&self, plugin_id: PluginId) -> StorageResult<()> {
        self.routes
            .lock()
            .unwrap()
            .retain(|_, route| route.plugin_id != plugin_id);
        Ok(())
    }
}

#[cfg(test)]
#[path = "in_memory_mcp_tool_route_repository_tests.rs"]
mod tests;
