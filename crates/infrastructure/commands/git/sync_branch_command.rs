use super::target;
use crate::ipc::IpcError;
use crate::request::SyncBranchCommandRequest;
use crate::response::SyncBranchCommandResponse;
use cyrano_application::request::SyncBranchUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::SyncBranchUseCase;
use tauri::State;

#[tauri::command]
pub async fn sync_branch_command(
    sync_branch: State<'_, SyncBranchUseCase>,
    request: SyncBranchCommandRequest,
) -> Result<SyncBranchCommandResponse, IpcError> {
    let response = sync_branch
        .execute(SyncBranchUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "sync_branch_command_tests.rs"]
mod tests;
