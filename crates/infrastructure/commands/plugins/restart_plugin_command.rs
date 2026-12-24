use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::RestartPluginCommandRequest;
use cyrano_application::request::RestartPluginUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::RestartPluginUseCase;
use tauri::State;

#[tauri::command]
pub async fn restart_plugin_command(
    restart_plugin: State<'_, RestartPluginUseCase>,
    request: RestartPluginCommandRequest,
) -> Result<(), IpcError> {
    Ok(restart_plugin
        .execute(RestartPluginUseCaseRequest {
            id: parse_id(&request.plugin_id, "plugin")?,
        })
        .await?)
}

#[cfg(test)]
#[path = "restart_plugin_command_tests.rs"]
mod tests;
