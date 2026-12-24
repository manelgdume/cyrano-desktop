use crate::ipc::IpcError;
use crate::response::ListTerminalsCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::terminals::ListTerminalsUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_terminals_command(
    list_terminals: State<'_, ListTerminalsUseCase>,
) -> Result<ListTerminalsCommandResponse, IpcError> {
    let response = list_terminals.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_terminals_command_tests.rs"]
mod tests;
