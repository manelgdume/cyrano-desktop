/// Input of [`resize_terminal_command`](crate::commands::terminals::resize_terminal_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResizeTerminalCommandRequest {
    pub terminal_id: String,
    pub cols: u16,
    pub rows: u16,
}
