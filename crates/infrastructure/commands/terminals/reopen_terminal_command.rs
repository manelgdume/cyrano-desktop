use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::ReopenTerminalCommandRequest;
use crate::response::ReopenTerminalCommandResponse;
use cyrano_application::request::ReopenTerminalUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::terminals::ReopenTerminalUseCase;
use tauri::State;

#[tauri::command]
pub async fn reopen_terminal_command(
    reopen_terminal: State<'_, ReopenTerminalUseCase>,
    request: ReopenTerminalCommandRequest,
) -> Result<ReopenTerminalCommandResponse, IpcError> {
    let response = reopen_terminal
        .execute(ReopenTerminalUseCaseRequest {
            id: parse_id(&request.terminal_id, "terminal")?,
            cols: request.cols,
            rows: request.rows,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "reopen_terminal_command_tests.rs"]
mod tests;
