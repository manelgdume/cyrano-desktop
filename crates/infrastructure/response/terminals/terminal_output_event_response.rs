use tauri_specta::Event;
/// Output of a terminal.
#[derive(Debug, Clone, serde::Serialize, specta::Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOutputEventResponse {
    pub terminal_id: String,
    pub data: String,
}
