use super::target;
use crate::ipc::IpcError;
use crate::request::ListStashesCommandRequest;
use crate::response::ListStashesCommandResponse;
use cyrano_application::request::ListStashesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListStashesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_stashes_command(
    list_stashes: State<'_, ListStashesUseCase>,
    request: ListStashesCommandRequest,
) -> Result<ListStashesCommandResponse, IpcError> {
    let response = list_stashes
        .execute(ListStashesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_stashes_command_tests.rs"]
mod tests;
