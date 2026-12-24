use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::WriteTerminalCommandRequest;
use cyrano_application::request::WriteTerminalUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::terminals::WriteTerminalUseCase;
use tauri::State;

#[tauri::command]
pub async fn write_terminal_command(
    write_terminal: State<'_, WriteTerminalUseCase>,
    request: WriteTerminalCommandRequest,
) -> Result<(), IpcError> {
    Ok(write_terminal.execute(WriteTerminalUseCaseRequest {
        id: parse_id(&request.terminal_id, "terminal")?,
        data: request.data,
    })?)
}

#[cfg(test)]
#[path = "write_terminal_command_tests.rs"]
mod tests;
