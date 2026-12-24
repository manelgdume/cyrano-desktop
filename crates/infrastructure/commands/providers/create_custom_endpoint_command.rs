use crate::ipc::IpcError;
use crate::request::CreateCustomEndpointCommandRequest;
use crate::response::CreateCustomEndpointCommandResponse;
use cyrano_application::request::CreateCustomEndpointUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::CreateCustomEndpointUseCase;
use tauri::State;

#[tauri::command]
pub async fn create_custom_endpoint_command(
    create_custom_endpoint: State<'_, CreateCustomEndpointUseCase>,
    request: CreateCustomEndpointCommandRequest,
) -> Result<CreateCustomEndpointCommandResponse, IpcError> {
    let response = create_custom_endpoint
        .execute(CreateCustomEndpointUseCaseRequest {
            name: request.name,
            base_url: request.base_url,
            api_key: request.api_key.filter(|k| !k.is_empty()),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "create_custom_endpoint_command_tests.rs"]
mod tests;
