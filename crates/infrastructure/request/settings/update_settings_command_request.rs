use crate::request::SettingsPatchRequest;

/// Input of [`update_settings_command`](crate::commands::settings::update_settings_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsCommandRequest {
    /// Only the settings that change.
    pub patch: SettingsPatchRequest,
}
