use crate::response::ServerProbeResponse;
use cyrano_application::response::ScanLocalServersUseCaseResponse;

/// Output of [`scan_local_servers_command`](crate::commands::providers::scan_local_servers_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ScanLocalServersCommandResponse {
    pub servers: Vec<ServerProbeResponse>,
}

impl From<ScanLocalServersUseCaseResponse> for ScanLocalServersCommandResponse {
    fn from(response: ScanLocalServersUseCaseResponse) -> Self {
        Self {
            servers: response.servers.into_iter().map(Into::into).collect(),
        }
    }
}
