/// Input of [`write_terminal_command`](crate::commands::terminals::write_terminal_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WriteTerminalCommandRequest {
    pub terminal_id: String,
    pub data: String,
}
