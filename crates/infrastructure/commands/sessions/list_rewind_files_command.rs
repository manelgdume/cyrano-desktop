use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::ListRewindFilesCommandRequest;
use crate::response::ListRewindFilesCommandResponse;
use cyrano_application::request::ListRewindFilesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::ListRewindFilesUseCase;
use tauri::State;

/// The files that rewinding to a prompt would take back.
#[tauri::command]
pub async fn list_rewind_files_command(
    list_rewind_files: State<'_, ListRewindFilesUseCase>,
    request: ListRewindFilesCommandRequest,
) -> Result<ListRewindFilesCommandResponse, IpcError> {
    let response = list_rewind_files
        .execute(ListRewindFilesUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
            message_id: parse_id(&request.message_id, "message")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_rewind_files_command_tests.rs"]
mod tests;
