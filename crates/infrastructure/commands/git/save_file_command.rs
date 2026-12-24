use super::target;
use crate::ipc::IpcError;
use crate::request::SaveFileCommandRequest;
use cyrano_application::request::SaveFileUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::SaveFileUseCase;
use tauri::State;

#[tauri::command]
pub async fn save_file_command(
    save_file: State<'_, SaveFileUseCase>,
    request: SaveFileCommandRequest,
) -> Result<(), IpcError> {
    Ok(save_file
        .execute(SaveFileUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            path: request.path,
            content: request.content,
        })
        .await?)
}

#[cfg(test)]
#[path = "save_file_command_tests.rs"]
mod tests;
