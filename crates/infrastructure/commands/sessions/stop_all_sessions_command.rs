use crate::ipc::IpcError;
use crate::response::StopAllSessionsCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::StopAllSessionsUseCase;
use tauri::State;

#[tauri::command]
pub async fn stop_all_sessions_command(
    stop_all_sessions: State<'_, StopAllSessionsUseCase>,
) -> Result<StopAllSessionsCommandResponse, IpcError> {
    let response = stop_all_sessions.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "stop_all_sessions_command_tests.rs"]
mod tests;
