use crate::ipc::IpcError;
use crate::response::ListPermissionRulesCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::permissions::ListPermissionRulesUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_permission_rules_command(
    list_permission_rules: State<'_, ListPermissionRulesUseCase>,
) -> Result<ListPermissionRulesCommandResponse, IpcError> {
    let response = list_permission_rules.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_permission_rules_command_tests.rs"]
mod tests;
