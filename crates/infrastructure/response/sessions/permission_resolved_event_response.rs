use tauri_specta::Event;
/// A permission request was answered.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct PermissionResolvedEventResponse {
    pub session_id: String,
    pub request_id: String,
}
