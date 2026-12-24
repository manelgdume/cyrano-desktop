use async_trait::async_trait;
use cyrano_domain::entities::{PluginId, PluginServer};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::PluginServerRepository;
use std::collections::HashMap;
use std::sync::Mutex;

/// The MCP server of each plugin and how it is doing.
#[derive(Default)]
pub struct InMemoryPluginServerRepository {
    servers: Mutex<HashMap<PluginId, PluginServer>>,
}

impl InMemoryPluginServerRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl PluginServerRepository for InMemoryPluginServerRepository {
    async fn save(&self, server: &PluginServer) -> StorageResult<()> {
        self.servers
            .lock()
            .unwrap()
            .insert(server.plugin_id, server.clone());
        Ok(())
    }

    async fn get(&self, plugin_id: PluginId) -> StorageResult<Option<PluginServer>> {
        Ok(self.servers.lock().unwrap().get(&plugin_id).cloned())
    }

    async fn list(&self) -> StorageResult<Vec<PluginServer>> {
        Ok(self.servers.lock().unwrap().values().cloned().collect())
    }

    async fn delete(&self, plugin_id: PluginId) -> StorageResult<bool> {
        Ok(self.servers.lock().unwrap().remove(&plugin_id).is_some())
    }
}

#[cfg(test)]
#[path = "in_memory_plugin_server_repository_tests.rs"]
mod tests;
