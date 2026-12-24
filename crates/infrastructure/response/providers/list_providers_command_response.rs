use crate::response::ProviderResponse;
use cyrano_application::response::ListProvidersUseCaseResponse;

/// Output of [`list_providers_command`](crate::commands::providers::list_providers_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListProvidersCommandResponse {
    pub providers: Vec<ProviderResponse>,
}

impl From<ListProvidersUseCaseResponse> for ListProvidersCommandResponse {
    fn from(response: ListProvidersUseCaseResponse) -> Self {
        Self {
            providers: response.providers.into_iter().map(Into::into).collect(),
        }
    }
}
