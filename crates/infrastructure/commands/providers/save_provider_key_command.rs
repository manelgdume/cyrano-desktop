use crate::ipc::IpcError;
use crate::request::SaveProviderKeyCommandRequest;
use cyrano_application::request::SaveProviderKeyUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::SaveProviderKeyUseCase;
use tauri::State;

/// Stores the key in the OS keychain; it never comes back to the UI.
#[tauri::command]
pub async fn save_provider_key_command(
    save_provider_key: State<'_, SaveProviderKeyUseCase>,
    request: SaveProviderKeyCommandRequest,
) -> Result<(), IpcError> {
    Ok(save_provider_key
        .execute(SaveProviderKeyUseCaseRequest {
            provider_id: request.provider_id,
            key: request.key,
        })
        .await?)
}

#[cfg(test)]
#[path = "save_provider_key_command_tests.rs"]
mod tests;
