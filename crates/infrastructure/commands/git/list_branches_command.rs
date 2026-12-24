use crate::ipc::IpcError;
use crate::request::{parse_id, ListBranchesCommandRequest};
use crate::response::ListBranchesCommandResponse;
use cyrano_application::request::ListBranchesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListBranchesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_branches_command(
    list_branches: State<'_, ListBranchesUseCase>,
    request: ListBranchesCommandRequest,
) -> Result<ListBranchesCommandResponse, IpcError> {
    let response = list_branches
        .execute(ListBranchesUseCaseRequest {
            project_id: parse_id(&request.project_id, "project")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_branches_command_tests.rs"]
mod tests;
