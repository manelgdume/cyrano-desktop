use crate::ipc::IpcError;
use crate::request::CloneRepositoryCommandRequest;
use crate::response::CloneRepositoryCommandResponse;
use cyrano_application::request::CloneRepositoryUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::CloneRepositoryUseCase;
use tauri::State;

#[tauri::command]
pub async fn clone_repository_command(
    clone_repository: State<'_, CloneRepositoryUseCase>,
    request: CloneRepositoryCommandRequest,
) -> Result<CloneRepositoryCommandResponse, IpcError> {
    let response = clone_repository
        .execute(CloneRepositoryUseCaseRequest {
            url: request.url,
            parent: request.parent,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "clone_repository_command_tests.rs"]
mod tests;
