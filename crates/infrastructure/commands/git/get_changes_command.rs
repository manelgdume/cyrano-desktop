use super::target;
use crate::ipc::IpcError;
use crate::request::GetChangesCommandRequest;
use crate::response::GetChangesCommandResponse;
use cyrano_application::request::GetChangesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetChangesUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_changes_command(
    get_changes: State<'_, GetChangesUseCase>,
    request: GetChangesCommandRequest,
) -> Result<GetChangesCommandResponse, IpcError> {
    let response = get_changes
        .execute(GetChangesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_changes_command_tests.rs"]
mod tests;
