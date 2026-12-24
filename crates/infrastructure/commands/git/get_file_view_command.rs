use super::target;
use crate::ipc::IpcError;
use crate::request::GetFileViewCommandRequest;
use crate::response::GetFileViewCommandResponse;
use cyrano_application::request::GetFileViewUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetFileViewUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_file_view_command(
    get_file_view: State<'_, GetFileViewUseCase>,
    request: GetFileViewCommandRequest,
) -> Result<GetFileViewCommandResponse, IpcError> {
    let response = get_file_view
        .execute(GetFileViewUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            path: request.path,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_file_view_command_tests.rs"]
mod tests;
