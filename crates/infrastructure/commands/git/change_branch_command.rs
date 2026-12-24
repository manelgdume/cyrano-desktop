use super::target;
use crate::ipc::IpcError;
use crate::request::ChangeBranchCommandRequest;
use crate::response::ChangeBranchCommandResponse;
use cyrano_application::request::ChangeBranchUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ChangeBranchUseCase;
use tauri::State;

#[tauri::command]
pub async fn change_branch_command(
    change_branch: State<'_, ChangeBranchUseCase>,
    request: ChangeBranchCommandRequest,
) -> Result<ChangeBranchCommandResponse, IpcError> {
    let response = change_branch
        .execute(ChangeBranchUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "change_branch_command_tests.rs"]
mod tests;
