use crate::response::DeltaKindResponse;
use tauri_specta::Event;

/// A piece of the assistant's reply or thinking while it streams.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct AssistantDeltaEventResponse {
    pub session_id: String,
    pub kind: DeltaKindResponse,
    pub text: String,
}
