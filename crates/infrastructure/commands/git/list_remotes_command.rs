use super::target;
use crate::ipc::IpcError;
use crate::request::ListRemotesCommandRequest;
use crate::response::ListRemotesCommandResponse;
use cyrano_application::request::ListRemotesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListRemotesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_remotes_command(
    list_remotes: State<'_, ListRemotesUseCase>,
    request: ListRemotesCommandRequest,
) -> Result<ListRemotesCommandResponse, IpcError> {
    let response = list_remotes
        .execute(ListRemotesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_remotes_command_tests.rs"]
mod tests;
