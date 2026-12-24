use super::target;
use crate::ipc::IpcError;
use crate::request::CreatePullRequestCommandRequest;
use crate::response::CreatePullRequestCommandResponse;
use cyrano_application::request::CreatePullRequestUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::CreatePullRequestUseCase;
use tauri::State;

#[tauri::command]
pub async fn create_pull_request_command(
    create_pull_request: State<'_, CreatePullRequestUseCase>,
    request: CreatePullRequestCommandRequest,
) -> Result<CreatePullRequestCommandResponse, IpcError> {
    let response = create_pull_request
        .execute(CreatePullRequestUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            title: request.title,
            body: request.body,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "create_pull_request_command_tests.rs"]
mod tests;
