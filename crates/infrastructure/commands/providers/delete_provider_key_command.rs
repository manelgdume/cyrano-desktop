use crate::ipc::IpcError;
use crate::request::DeleteProviderKeyCommandRequest;
use cyrano_application::request::DeleteProviderKeyUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::DeleteProviderKeyUseCase;
use tauri::State;

#[tauri::command]
pub async fn delete_provider_key_command(
    delete_provider_key: State<'_, DeleteProviderKeyUseCase>,
    request: DeleteProviderKeyCommandRequest,
) -> Result<(), IpcError> {
    Ok(delete_provider_key
        .execute(DeleteProviderKeyUseCaseRequest {
            provider_id: &request.provider_id,
        })
        .await?)
}

#[cfg(test)]
#[path = "delete_provider_key_command_tests.rs"]
mod tests;
