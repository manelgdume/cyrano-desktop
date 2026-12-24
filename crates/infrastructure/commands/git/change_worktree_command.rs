use super::target;
use crate::ipc::IpcError;
use crate::request::ChangeWorktreeCommandRequest;
use crate::response::ChangeWorktreeCommandResponse;
use cyrano_application::request::ChangeWorktreeUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ChangeWorktreeUseCase;
use tauri::State;

#[tauri::command]
pub async fn change_worktree_command(
    change_worktree: State<'_, ChangeWorktreeUseCase>,
    request: ChangeWorktreeCommandRequest,
) -> Result<ChangeWorktreeCommandResponse, IpcError> {
    let response = change_worktree
        .execute(ChangeWorktreeUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "change_worktree_command_tests.rs"]
mod tests;
