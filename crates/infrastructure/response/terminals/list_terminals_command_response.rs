use crate::response::TerminalResponse;
use cyrano_application::response::ListTerminalsUseCaseResponse;

/// Output of [`list_terminals_command`](crate::commands::terminals::list_terminals_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListTerminalsCommandResponse {
    pub terminals: Vec<TerminalResponse>,
}

impl From<ListTerminalsUseCaseResponse> for ListTerminalsCommandResponse {
    fn from(response: ListTerminalsUseCaseResponse) -> Self {
        Self {
            terminals: response.terminals.into_iter().map(Into::into).collect(),
        }
    }
}
