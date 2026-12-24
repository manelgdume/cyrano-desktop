use crate::response::SettingsResponse;
use cyrano_application::response::GetSettingsUseCaseResponse;

/// Output of [`get_settings_command`](crate::commands::settings::get_settings_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetSettingsCommandResponse {
    pub settings: SettingsResponse,
}

impl From<GetSettingsUseCaseResponse> for GetSettingsCommandResponse {
    fn from(response: GetSettingsUseCaseResponse) -> Self {
        Self {
            settings: response.settings.into(),
        }
    }
}
