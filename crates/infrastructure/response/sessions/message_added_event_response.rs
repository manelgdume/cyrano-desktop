use crate::response::MessageResponse;
use tauri_specta::Event;

/// A message was stored in a session's conversation.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct MessageAddedEventResponse {
    pub message: MessageResponse,
}
