use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CustomEndpointResponse {
    pub id: String,
    pub name: String,
    pub base_url: String,
}
