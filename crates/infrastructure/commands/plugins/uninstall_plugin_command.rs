use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::UninstallPluginCommandRequest;
use cyrano_application::request::UninstallPluginUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::UninstallPluginUseCase;
use tauri::State;

#[tauri::command]
pub async fn uninstall_plugin_command(
    uninstall_plugin: State<'_, UninstallPluginUseCase>,
    request: UninstallPluginCommandRequest,
) -> Result<(), IpcError> {
    Ok(uninstall_plugin
        .execute(UninstallPluginUseCaseRequest {
            id: parse_id(&request.plugin_id, "plugin")?,
        })
        .await?)
}

#[cfg(test)]
#[path = "uninstall_plugin_command_tests.rs"]
mod tests;
