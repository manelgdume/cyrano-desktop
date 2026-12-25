use super::target;
use crate::ipc::IpcError;
use crate::request::GetBranchFileCommandRequest;
use crate::response::GetBranchFileCommandResponse;
use cyrano_application::request::GetBranchFileUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetBranchFileUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_branch_file_command(
    get_branch_file: State<'_, GetBranchFileUseCase>,
    request: GetBranchFileCommandRequest,
) -> Result<GetBranchFileCommandResponse, IpcError> {
    let response = get_branch_file
        .execute(GetBranchFileUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            branch: request.branch,
            path: request.path,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_branch_file_command_tests.rs"]
mod tests;
