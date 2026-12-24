use tauri_specta::Event;
/// Files changed in the project root or in a session's worktree.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct ChangesUpdatedEventResponse {
    pub project_id: String,
    pub session_id: Option<String>,
}
