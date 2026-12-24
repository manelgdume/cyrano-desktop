use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::DeletePermissionRuleCommandRequest;
use cyrano_application::request::DeletePermissionRuleUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::permissions::DeletePermissionRuleUseCase;
use tauri::State;

#[tauri::command]
pub async fn delete_permission_rule_command(
    delete_permission_rule: State<'_, DeletePermissionRuleUseCase>,
    request: DeletePermissionRuleCommandRequest,
) -> Result<(), IpcError> {
    Ok(delete_permission_rule
        .execute(DeletePermissionRuleUseCaseRequest {
            id: parse_id(&request.rule_id, "permission rule")?,
        })
        .await?)
}

#[cfg(test)]
#[path = "delete_permission_rule_command_tests.rs"]
mod tests;
