use crate::response::ToolCallResponse;
use tauri_specta::Event;

/// A tool call started, changed status or finished.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct ToolCallUpdatedEventResponse {
    pub call: ToolCallResponse,
}
