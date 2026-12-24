use crate::response::{ProviderUsageResponse, SessionUsageResponse, UsageTotalResponse};
use cyrano_application::response::GetUsageUseCaseResponse;

/// Output of [`get_usage_command`](crate::commands::usage::get_usage_command). Every list starts
/// with the most expensive.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetUsageCommandResponse {
    pub total: UsageTotalResponse,
    pub providers: Vec<ProviderUsageResponse>,
    pub sessions: Vec<SessionUsageResponse>,
}

impl From<GetUsageUseCaseResponse> for GetUsageCommandResponse {
    fn from(response: GetUsageUseCaseResponse) -> Self {
        Self {
            total: response.total.into(),
            providers: response.providers.into_iter().map(Into::into).collect(),
            sessions: response.sessions.into_iter().map(Into::into).collect(),
        }
    }
}
