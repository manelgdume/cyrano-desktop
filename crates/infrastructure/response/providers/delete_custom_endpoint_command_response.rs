use crate::response::SettingsResponse;
use cyrano_application::response::DeleteCustomEndpointUseCaseResponse;

/// Output of [`delete_custom_endpoint_command`](crate::commands::providers::delete_custom_endpoint_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCustomEndpointCommandResponse {
    pub settings: SettingsResponse,
}

impl From<DeleteCustomEndpointUseCaseResponse> for DeleteCustomEndpointCommandResponse {
    fn from(response: DeleteCustomEndpointUseCaseResponse) -> Self {
        Self {
            settings: response.settings.into(),
        }
    }
}
