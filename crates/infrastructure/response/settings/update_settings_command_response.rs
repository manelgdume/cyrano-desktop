use crate::response::SettingsResponse;
use cyrano_application::response::UpdateSettingsUseCaseResponse;

/// Output of [`update_settings_command`](crate::commands::settings::update_settings_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsCommandResponse {
    pub settings: SettingsResponse,
}

impl From<UpdateSettingsUseCaseResponse> for UpdateSettingsCommandResponse {
    fn from(response: UpdateSettingsUseCaseResponse) -> Self {
        Self {
            settings: response.settings.into(),
        }
    }
}
