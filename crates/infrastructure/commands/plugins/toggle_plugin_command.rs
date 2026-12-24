use crate::ipc::IpcError;
use crate::request::{parse_id, TogglePluginCommandRequest};
use cyrano_application::request::TogglePluginUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::TogglePluginUseCase;
use tauri::State;

#[tauri::command]
pub async fn toggle_plugin_command(
    toggle_plugin: State<'_, TogglePluginUseCase>,
    request: TogglePluginCommandRequest,
) -> Result<(), IpcError> {
    Ok(toggle_plugin
        .execute(TogglePluginUseCaseRequest {
            id: parse_id(&request.plugin_id, "plugin")?,
            enabled: request.enabled,
        })
        .await?)
}

#[cfg(test)]
#[path = "toggle_plugin_command_tests.rs"]
mod tests;
