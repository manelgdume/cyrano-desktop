use super::target;
use crate::ipc::IpcError;
use crate::request::GetPullRequestCommandRequest;
use crate::response::GetPullRequestCommandResponse;
use cyrano_application::request::GetPullRequestUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetPullRequestUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_pull_request_command(
    get_pull_request: State<'_, GetPullRequestUseCase>,
    request: GetPullRequestCommandRequest,
) -> Result<GetPullRequestCommandResponse, IpcError> {
    let response = get_pull_request
        .execute(GetPullRequestUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_pull_request_command_tests.rs"]
mod tests;
