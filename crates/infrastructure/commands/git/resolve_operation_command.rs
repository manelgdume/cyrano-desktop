use super::target;
use crate::ipc::IpcError;
use crate::request::ResolveOperationCommandRequest;
use crate::response::ResolveOperationCommandResponse;
use cyrano_application::request::ResolveOperationUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ResolveOperationUseCase;
use tauri::State;

#[tauri::command]
pub async fn resolve_operation_command(
    resolve_operation: State<'_, ResolveOperationUseCase>,
    request: ResolveOperationCommandRequest,
) -> Result<ResolveOperationCommandResponse, IpcError> {
    let response = resolve_operation
        .execute(ResolveOperationUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action: request.action.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "resolve_operation_command_tests.rs"]
mod tests;
