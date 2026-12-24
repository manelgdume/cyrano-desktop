use cyrano_domain::entities::ServerProbe;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ServerProbeResponse {
    pub id: String,
    pub base_url: String,
    pub reachable: bool,
    pub models: Vec<String>,
    pub error: Option<String>,
}

impl From<ServerProbe> for ServerProbeResponse {
    fn from(probe: ServerProbe) -> Self {
        Self {
            id: probe.id,
            base_url: probe.base_url,
            reachable: probe.reachable,
            models: probe.models,
            error: probe.error,
        }
    }
}
