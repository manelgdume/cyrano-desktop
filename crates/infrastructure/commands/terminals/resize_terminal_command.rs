use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::ResizeTerminalCommandRequest;
use cyrano_application::request::ResizeTerminalUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::terminals::ResizeTerminalUseCase;
use tauri::State;

#[tauri::command]
pub async fn resize_terminal_command(
    resize_terminal: State<'_, ResizeTerminalUseCase>,
    request: ResizeTerminalCommandRequest,
) -> Result<(), IpcError> {
    Ok(resize_terminal.execute(ResizeTerminalUseCaseRequest {
        id: parse_id(&request.terminal_id, "terminal")?,
        cols: request.cols,
        rows: request.rows,
    })?)
}

#[cfg(test)]
#[path = "resize_terminal_command_tests.rs"]
mod tests;
