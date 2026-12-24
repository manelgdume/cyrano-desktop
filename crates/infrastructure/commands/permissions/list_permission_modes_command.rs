use crate::ipc::IpcError;
use crate::response::ListPermissionModesCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::permissions::ListPermissionModesUseCase;
use tauri::State;

#[tauri::command]
pub fn list_permission_modes_command(
    list_permission_modes: State<'_, ListPermissionModesUseCase>,
) -> Result<ListPermissionModesCommandResponse, IpcError> {
    Ok(list_permission_modes.execute().into())
}

#[cfg(test)]
#[path = "list_permission_modes_command_tests.rs"]
mod tests;
