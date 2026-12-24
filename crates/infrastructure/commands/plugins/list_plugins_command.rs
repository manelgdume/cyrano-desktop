use crate::ipc::IpcError;
use crate::response::ListPluginsCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::ListPluginsUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_plugins_command(
    list_plugins: State<'_, ListPluginsUseCase>,
) -> Result<ListPluginsCommandResponse, IpcError> {
    Ok(list_plugins.execute().await?.into())
}

#[cfg(test)]
#[path = "list_plugins_command_tests.rs"]
mod tests;
