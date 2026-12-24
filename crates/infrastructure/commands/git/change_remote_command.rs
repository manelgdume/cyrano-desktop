use super::target;
use crate::ipc::IpcError;
use crate::request::ChangeRemoteCommandRequest;
use crate::response::ChangeRemoteCommandResponse;
use cyrano_application::request::ChangeRemoteUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ChangeRemoteUseCase;
use tauri::State;

#[tauri::command]
pub async fn change_remote_command(
    change_remote: State<'_, ChangeRemoteUseCase>,
    request: ChangeRemoteCommandRequest,
) -> Result<ChangeRemoteCommandResponse, IpcError> {
    let response = change_remote
        .execute(ChangeRemoteUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "change_remote_command_tests.rs"]
mod tests;
