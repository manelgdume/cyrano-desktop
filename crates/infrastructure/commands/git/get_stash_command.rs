use super::target;
use crate::ipc::IpcError;
use crate::request::GetStashCommandRequest;
use crate::response::GetStashCommandResponse;
use cyrano_application::request::GetStashUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetStashUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_stash_command(
    get_stash: State<'_, GetStashUseCase>,
    request: GetStashCommandRequest,
) -> Result<GetStashCommandResponse, IpcError> {
    let response = get_stash
        .execute(GetStashUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            id: request.id,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_stash_command_tests.rs"]
mod tests;
