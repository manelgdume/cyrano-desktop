use tauri_specta::Event;
/// A terminal's process ended.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct TerminalExitedEventResponse {
    pub terminal_id: String,
    pub code: Option<i32>,
}
