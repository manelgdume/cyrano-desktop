use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::CloseTerminalCommandRequest;
use cyrano_application::request::CloseTerminalUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::terminals::CloseTerminalUseCase;
use tauri::State;

#[tauri::command]
pub async fn close_terminal_command(
    close_terminal: State<'_, CloseTerminalUseCase>,
    request: CloseTerminalCommandRequest,
) -> Result<(), IpcError> {
    Ok(close_terminal
        .execute(CloseTerminalUseCaseRequest {
            id: parse_id(&request.terminal_id, "terminal")?,
        })
        .await?)
}

#[cfg(test)]
#[path = "close_terminal_command_tests.rs"]
mod tests;
