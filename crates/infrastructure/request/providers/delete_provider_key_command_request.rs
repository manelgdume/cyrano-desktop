/// Input of [`delete_provider_key_command`](crate::commands::providers::delete_provider_key_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteProviderKeyCommandRequest {
    pub provider_id: String,
}
