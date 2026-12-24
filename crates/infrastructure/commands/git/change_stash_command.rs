use super::target;
use crate::ipc::IpcError;
use crate::request::ChangeStashCommandRequest;
use crate::response::ChangeStashCommandResponse;
use cyrano_application::request::ChangeStashUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ChangeStashUseCase;
use tauri::State;

#[tauri::command]
pub async fn change_stash_command(
    change_stash: State<'_, ChangeStashUseCase>,
    request: ChangeStashCommandRequest,
) -> Result<ChangeStashCommandResponse, IpcError> {
    let response = change_stash
        .execute(ChangeStashUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "change_stash_command_tests.rs"]
mod tests;
