use crate::ipc::IpcError;
use crate::request::{parse_id, SwitchBranchCommandRequest};
use crate::response::SwitchBranchCommandResponse;
use cyrano_application::request::SwitchBranchUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::SwitchBranchUseCase;
use tauri::State;

#[tauri::command]
pub async fn switch_branch_command(
    switch_branch: State<'_, SwitchBranchUseCase>,
    request: SwitchBranchCommandRequest,
) -> Result<SwitchBranchCommandResponse, IpcError> {
    let response = switch_branch
        .execute(SwitchBranchUseCaseRequest {
            project_id: parse_id(&request.project_id, "project")?,
            branch: request.branch,
            create: request.create,
            start: request.start,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "switch_branch_command_tests.rs"]
mod tests;
