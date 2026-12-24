/// Input of [`create_custom_endpoint_command`](crate::commands::providers::create_custom_endpoint_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomEndpointCommandRequest {
    pub name: String,
    pub base_url: String,
    /// Goes to the OS keychain; empty means none.
    pub api_key: Option<String>,
}
