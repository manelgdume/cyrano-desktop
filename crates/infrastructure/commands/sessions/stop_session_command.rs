use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::StopSessionCommandRequest;
use crate::response::StopSessionCommandResponse;
use cyrano_application::request::StopSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::StopSessionUseCase;
use tauri::State;

#[tauri::command]
pub async fn stop_session_command(
    stop_session: State<'_, StopSessionUseCase>,
    request: StopSessionCommandRequest,
) -> Result<StopSessionCommandResponse, IpcError> {
    let response = stop_session
        .execute(StopSessionUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "stop_session_command_tests.rs"]
mod tests;
