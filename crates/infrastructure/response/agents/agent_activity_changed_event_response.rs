use crate::response::AgentActivityResponse;
use tauri_specta::Event;

/// An agent does something other than writing, until it writes again or its run ends.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct AgentActivityChangedEventResponse {
    pub session_id: String,
    pub activity: AgentActivityResponse,
}
