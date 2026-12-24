use crate::ipc::IpcError;
use crate::request::UpdateSettingsCommandRequest;
use crate::response::UpdateSettingsCommandResponse;
use cyrano_application::request::UpdateSettingsUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::settings::UpdateSettingsUseCase;
use tauri::State;

#[tauri::command]
pub async fn update_settings_command(
    update_settings: State<'_, UpdateSettingsUseCase>,
    request: UpdateSettingsCommandRequest,
) -> Result<UpdateSettingsCommandResponse, IpcError> {
    let response = update_settings
        .execute(UpdateSettingsUseCaseRequest {
            patch: request.patch.try_into()?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "update_settings_command_tests.rs"]
mod tests;
