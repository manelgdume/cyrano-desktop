use crate::ipc::IpcError;
use crate::request::OpenTerminalCommandRequest;
use crate::request::{parse_id, parse_opt_id};
use crate::response::OpenTerminalCommandResponse;
use cyrano_application::request::OpenTerminalUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::terminals::OpenTerminalUseCase;
use tauri::State;

#[tauri::command]
pub async fn open_terminal_command(
    open_terminal: State<'_, OpenTerminalUseCase>,
    request: OpenTerminalCommandRequest,
) -> Result<OpenTerminalCommandResponse, IpcError> {
    let response = open_terminal
        .execute(OpenTerminalUseCaseRequest {
            project_id: parse_id(&request.project_id, "project")?,
            in_session: parse_opt_id(request.in_session.as_deref(), "session")?,
            cols: request.cols,
            rows: request.rows,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "open_terminal_command_tests.rs"]
mod tests;
