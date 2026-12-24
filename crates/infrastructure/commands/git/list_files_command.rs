use super::target;
use crate::ipc::IpcError;
use crate::request::ListFilesCommandRequest;
use crate::response::ListFilesCommandResponse;
use cyrano_application::request::ListFilesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListFilesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_files_command(
    list_files: State<'_, ListFilesUseCase>,
    request: ListFilesCommandRequest,
) -> Result<ListFilesCommandResponse, IpcError> {
    let response = list_files
        .execute(ListFilesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_files_command_tests.rs"]
mod tests;
