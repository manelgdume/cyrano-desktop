use crate::ipc::IpcError;
use crate::response::GetSettingsCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::settings::GetSettingsUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_settings_command(
    get_settings: State<'_, GetSettingsUseCase>,
) -> Result<GetSettingsCommandResponse, IpcError> {
    let response = get_settings.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_settings_command_tests.rs"]
mod tests;
