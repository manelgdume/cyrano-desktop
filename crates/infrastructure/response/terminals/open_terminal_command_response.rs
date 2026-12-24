use crate::response::TerminalResponse;
use cyrano_application::response::OpenTerminalUseCaseResponse;

/// Output of [`open_terminal_command`](crate::commands::terminals::open_terminal_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenTerminalCommandResponse {
    pub terminal: TerminalResponse,
}

impl From<OpenTerminalUseCaseResponse> for OpenTerminalCommandResponse {
    fn from(response: OpenTerminalUseCaseResponse) -> Self {
        Self {
            terminal: response.terminal.into(),
        }
    }
}
