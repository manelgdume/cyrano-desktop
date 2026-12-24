use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalServerResponse {
    pub id: String,
    pub label: String,
    pub base_url: String,
    pub enabled: bool,
}
