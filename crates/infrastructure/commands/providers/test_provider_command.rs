use crate::ipc::IpcError;
use crate::request::TestProviderCommandRequest;
use cyrano_application::request::TestProviderUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::TestProviderUseCase;
use tauri::State;

#[tauri::command]
pub async fn test_provider_command(
    test_provider: State<'_, TestProviderUseCase>,
    request: TestProviderCommandRequest,
) -> Result<(), IpcError> {
    Ok(test_provider
        .execute(TestProviderUseCaseRequest {
            provider_id: &request.provider_id,
        })
        .await?)
}

#[cfg(test)]
#[path = "test_provider_command_tests.rs"]
mod tests;
