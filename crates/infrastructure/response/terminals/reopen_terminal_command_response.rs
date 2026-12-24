use crate::response::TerminalResponse;
use cyrano_application::response::ReopenTerminalUseCaseResponse;

/// Output of [`reopen_terminal_command`](crate::commands::terminals::reopen_terminal_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReopenTerminalCommandResponse {
    pub terminal: TerminalResponse,
}

impl From<ReopenTerminalUseCaseResponse> for ReopenTerminalCommandResponse {
    fn from(response: ReopenTerminalUseCaseResponse) -> Self {
        Self {
            terminal: response.terminal.into(),
        }
    }
}
