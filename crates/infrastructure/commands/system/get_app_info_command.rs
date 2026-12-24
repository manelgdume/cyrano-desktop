use crate::ipc::IpcError;
use crate::response::GetAppInfoCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::system::GetAppInfoUseCase;
use tauri::State;

#[tauri::command]
pub fn get_app_info_command(
    get_app_info: State<'_, GetAppInfoUseCase>,
) -> Result<GetAppInfoCommandResponse, IpcError> {
    let response = get_app_info.execute()?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_app_info_command_tests.rs"]
mod tests;
