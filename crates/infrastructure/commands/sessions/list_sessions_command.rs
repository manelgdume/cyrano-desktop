use crate::ipc::IpcError;
use crate::response::ListSessionsCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::ListSessionsUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_sessions_command(
    list_sessions: State<'_, ListSessionsUseCase>,
) -> Result<ListSessionsCommandResponse, IpcError> {
    let response = list_sessions.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_sessions_command_tests.rs"]
mod tests;
