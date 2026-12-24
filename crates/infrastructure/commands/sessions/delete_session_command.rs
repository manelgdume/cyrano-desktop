use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::DeleteSessionCommandRequest;
use cyrano_application::request::DeleteSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::DeleteSessionUseCase;
use tauri::State;

#[tauri::command]
pub async fn delete_session_command(
    delete_session: State<'_, DeleteSessionUseCase>,
    request: DeleteSessionCommandRequest,
) -> Result<(), IpcError> {
    delete_session
        .execute(DeleteSessionUseCaseRequest {
            id: parse_id(&request.session_id, "session")?,
        })
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "delete_session_command_tests.rs"]
mod tests;
