use crate::request::ConnectPluginServerServiceRequest;
use crate::response::ConnectPluginServerServiceResponse;
use cyrano_domain::entities::{Plugin, PluginId, PluginServer, ServerState};
use cyrano_domain::ports::{ConnectMcpServer, ConnectMcpServerInput, EmitEvent};
use cyrano_domain::repositories::{PluginServerRepository, SecretRepository};
use cyrano_domain::value_objects::{DomainEvent, McpTransport, PluginSpec};
use cyrano_shared::errors::OrLog;
use std::sync::Arc;

/// What [`ConnectPluginServerService`] needs.
pub struct ConnectPluginServerServiceDeps {
    pub connect: Arc<dyn ConnectMcpServer>,
    pub events: Arc<dyn EmitEvent>,
    pub servers: Arc<dyn PluginServerRepository>,
    /// Tokens and keys the server needs, from the OS keychain.
    pub secrets: Arc<dyn SecretRepository>,
}

/// Connects a plugin's MCP server if it is not connected (or failed) yet, and returns its
/// state. Plugins without a server get an empty state.
pub struct ConnectPluginServerService {
    deps: ConnectPluginServerServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ConnectPluginServerService {
    pub fn new(deps: ConnectPluginServerServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ConnectPluginServerServiceRequest<'a>,
    ) -> ConnectPluginServerServiceResponse {
        let ConnectPluginServerServiceRequest { plugin } = request;
        let PluginSpec::Mcp { transport } = &plugin.spec else {
            return ConnectPluginServerServiceResponse {
                state: ServerState::default(),
            };
        };
        if let Some(state) = self.settled_state(plugin.id).await {
            return ConnectPluginServerServiceResponse { state };
        }
        let state = match self.secret_values(plugin).await {
            Ok(values) => {
                self.connect_server(plugin.id, &transport.with_secret_values(values))
                    .await
            }
            Err(error) => Self::failed(error),
        };
        let server = PluginServer {
            plugin_id: plugin.id,
            state: state.clone(),
        };
        self.deps
            .servers
            .save(&server)
            .await
            .or_log("keep the state of a plugin server");
        self.deps.events.execute(DomainEvent::PluginsUpdated);
        ConnectPluginServerServiceResponse { state }
    }
}

impl ConnectPluginServerService {
    /// The stored state of a server that already connected or already failed.
    async fn settled_state(&self, id: PluginId) -> Option<ServerState> {
        self.deps
            .servers
            .get(id)
            .await
            .ok()
            .flatten()
            .map(|server| server.state)
            .filter(|state| state.connected || state.error.is_some())
    }

    /// The server's tokens and keys, read from the keychain.
    async fn secret_values(&self, plugin: &Plugin) -> Result<Vec<(String, String)>, String> {
        let mut values = Vec::new();
        for name in plugin.secret_names() {
            let value = self
                .deps
                .secrets
                .get(&plugin.secret_key(name))
                .await
                .map_err(|e| e.to_string())?
                .ok_or_else(|| format!("{name} is not in the keychain. Reinstall the plugin to set it."))?;
            values.push((name.clone(), value));
        }
        Ok(values)
    }

    fn failed(error: String) -> ServerState {
        ServerState {
            connected: false,
            tools: vec![],
            error: Some(error),
        }
    }

    /// Connects and lists its tools; a failure is kept as the server's error.
    async fn connect_server(&self, id: PluginId, transport: &McpTransport) -> ServerState {
        match self
            .deps
            .connect
            .execute(ConnectMcpServerInput { id, transport })
            .await
        {
            Ok(tools) => ServerState {
                connected: true,
                tools,
                error: None,
            },
            Err(error) => Self::failed(error.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "connect_plugin_server_service_tests.rs"]
mod tests;
