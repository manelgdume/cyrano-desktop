use cyrano_domain::entities::LocalServer;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalServerRequest {
    pub id: String,
    pub label: String,
    pub base_url: String,
    pub enabled: bool,
}

impl From<LocalServerRequest> for LocalServer {
    fn from(server: LocalServerRequest) -> Self {
        Self {
            id: server.id,
            label: server.label,
            base_url: server.base_url,
            enabled: server.enabled,
        }
    }
}
