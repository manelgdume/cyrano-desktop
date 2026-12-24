use crate::response::AgentRunResponse;
use tauri_specta::Event;

/// A run started, waits for something, ended or used more context.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunUpdatedEventResponse {
    pub run: AgentRunResponse,
}
