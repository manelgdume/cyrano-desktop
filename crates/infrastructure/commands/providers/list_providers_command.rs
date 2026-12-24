use crate::ipc::IpcError;
use crate::response::ListProvidersCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::ListProvidersUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_providers_command(
    list_providers: State<'_, ListProvidersUseCase>,
) -> Result<ListProvidersCommandResponse, IpcError> {
    let response = list_providers.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_providers_command_tests.rs"]
mod tests;
