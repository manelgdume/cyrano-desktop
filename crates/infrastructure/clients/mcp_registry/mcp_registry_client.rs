use super::mcp_registry_wire::ServerList;
use cyrano_domain::exceptions::{PluginError, PluginResult};
use reqwest::Url;
use std::time::Duration;

/// Asks the MCP Registry (<https://registry.modelcontextprotocol.io>) for its servers.
pub struct McpRegistryClient {
    url: String,
    http: reqwest::Client,
}

impl McpRegistryClient {
    /// The official one.
    pub const URL: &str = "https://registry.modelcontextprotocol.io/v0.1/servers";
    const PAGE_SIZE: u32 = 30;
    const TIMEOUT: Duration = Duration::from_secs(15);

    pub fn new(url: &str) -> Self {
        Self {
            url: url.trim_end_matches('/').to_string(),
            http: reqwest::Client::builder()
                .user_agent(concat!("cyrano/", env!("CARGO_PKG_VERSION")))
                .timeout(Self::TIMEOUT)
                .build()
                .unwrap_or_default(),
        }
    }

    /// One page of the latest version of each server. `cursor` comes with the page before.
    pub(crate) async fn list_servers(&self, search: &str, cursor: Option<&str>) -> PluginResult<ServerList> {
        let mut query = vec![
            ("limit", Self::PAGE_SIZE.to_string()),
            ("version", "latest".into()),
            ("search", search.into()),
        ];
        query.extend(cursor.map(|cursor| ("cursor", cursor.to_string())));
        let url = Url::parse_with_params(&self.url, &query).map_err(Self::failure)?;
        self.http
            .get(url)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(Self::failure)?
            .json()
            .await
            .map_err(|error| Self::failure(format!("unexpected answer ({error})")))
    }

    fn failure(reason: impl std::fmt::Display) -> PluginError {
        PluginError::registry_unavailable(format!("MCP registry: {reason}"))
    }
}

#[cfg(test)]
#[path = "mcp_registry_client_tests.rs"]
mod tests;
