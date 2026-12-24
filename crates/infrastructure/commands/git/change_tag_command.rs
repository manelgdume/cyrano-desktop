use super::target;
use crate::ipc::IpcError;
use crate::request::ChangeTagCommandRequest;
use crate::response::ChangeTagCommandResponse;
use cyrano_application::request::ChangeTagUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ChangeTagUseCase;
use tauri::State;

#[tauri::command]
pub async fn change_tag_command(
    change_tag: State<'_, ChangeTagUseCase>,
    request: ChangeTagCommandRequest,
) -> Result<ChangeTagCommandResponse, IpcError> {
    let response = change_tag
        .execute(ChangeTagUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "change_tag_command_tests.rs"]
mod tests;
