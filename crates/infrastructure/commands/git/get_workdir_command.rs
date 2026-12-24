use super::target;
use crate::ipc::IpcError;
use crate::request::GetWorkdirCommandRequest;
use crate::response::GetWorkdirCommandResponse;
use cyrano_application::request::GetWorkdirUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetWorkdirUseCase;
use tauri::State;

/// The folder git and the editor work in (worktree or project root), for "Open in editor".
#[tauri::command]
pub async fn get_workdir_command(
    get_workdir: State<'_, GetWorkdirUseCase>,
    request: GetWorkdirCommandRequest,
) -> Result<GetWorkdirCommandResponse, IpcError> {
    let response = get_workdir
        .execute(GetWorkdirUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_workdir_command_tests.rs"]
mod tests;
