/// Input of [`close_terminal_command`](crate::commands::terminals::close_terminal_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CloseTerminalCommandRequest {
    pub terminal_id: String,
}
