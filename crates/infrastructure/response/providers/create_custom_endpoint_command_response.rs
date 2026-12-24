use crate::response::SettingsResponse;
use cyrano_application::response::CreateCustomEndpointUseCaseResponse;

/// Output of [`create_custom_endpoint_command`](crate::commands::providers::create_custom_endpoint_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomEndpointCommandResponse {
    pub settings: SettingsResponse,
}

impl From<CreateCustomEndpointUseCaseResponse> for CreateCustomEndpointCommandResponse {
    fn from(response: CreateCustomEndpointUseCaseResponse) -> Self {
        Self {
            settings: response.settings.into(),
        }
    }
}
