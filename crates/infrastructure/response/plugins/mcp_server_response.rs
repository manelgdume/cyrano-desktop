use cyrano_domain::entities::ServerState;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct McpServerResponse {
    pub connected: bool,
    pub tools: Vec<String>,
    pub error: Option<String>,
}

impl From<ServerState> for McpServerResponse {
    fn from(server: ServerState) -> Self {
        Self {
            connected: server.connected,
            tools: server.tools.into_iter().map(|t| t.name).collect(),
            error: server.error,
        }
    }
}
