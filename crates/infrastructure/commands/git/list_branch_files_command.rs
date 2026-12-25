use super::target;
use crate::ipc::IpcError;
use crate::request::ListBranchFilesCommandRequest;
use crate::response::ListBranchFilesCommandResponse;
use cyrano_application::request::ListBranchFilesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListBranchFilesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_branch_files_command(
    list_branch_files: State<'_, ListBranchFilesUseCase>,
    request: ListBranchFilesCommandRequest,
) -> Result<ListBranchFilesCommandResponse, IpcError> {
    let response = list_branch_files
        .execute(ListBranchFilesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            branch: request.branch,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_branch_files_command_tests.rs"]
mod tests;
