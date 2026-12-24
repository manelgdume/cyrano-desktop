/// Input of [`save_provider_key_command`](crate::commands::providers::save_provider_key_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveProviderKeyCommandRequest {
    pub provider_id: String,
    pub key: String,
}
