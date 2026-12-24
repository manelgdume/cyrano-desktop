use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::ResolvePermissionCommandRequest;
use cyrano_application::request::ResolvePermissionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::ResolvePermissionUseCase;
use tauri::State;

#[tauri::command]
pub async fn resolve_permission_command(
    resolve_permission: State<'_, ResolvePermissionUseCase>,
    request: ResolvePermissionCommandRequest,
) -> Result<(), IpcError> {
    Ok(resolve_permission.execute(ResolvePermissionUseCaseRequest {
        id: parse_id(&request.request_id, "permission request")?,
        decision: request.decision.into(),
    })?)
}

#[cfg(test)]
#[path = "resolve_permission_command_tests.rs"]
mod tests;
