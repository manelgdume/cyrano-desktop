use crate::response::SessionResponse;
use tauri_specta::Event;

/// A session changed: title, model, worktree…
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct SessionUpdatedEventResponse {
    pub session: SessionResponse,
}
