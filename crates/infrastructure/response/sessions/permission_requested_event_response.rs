use crate::response::PermissionRequestResponse;
use tauri_specta::Event;

/// The agent waits for the user to allow a tool call.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestedEventResponse {
    pub request: PermissionRequestResponse,
}
