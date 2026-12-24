/// Input of [`delete_custom_endpoint_command`](crate::commands::providers::delete_custom_endpoint_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCustomEndpointCommandRequest {
    pub endpoint_id: String,
}
