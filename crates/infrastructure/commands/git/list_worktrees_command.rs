use super::target;
use crate::ipc::IpcError;
use crate::request::ListWorktreesCommandRequest;
use crate::response::ListWorktreesCommandResponse;
use cyrano_application::request::ListWorktreesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListWorktreesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_worktrees_command(
    list_worktrees: State<'_, ListWorktreesUseCase>,
    request: ListWorktreesCommandRequest,
) -> Result<ListWorktreesCommandResponse, IpcError> {
    let response = list_worktrees
        .execute(ListWorktreesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_worktrees_command_tests.rs"]
mod tests;
