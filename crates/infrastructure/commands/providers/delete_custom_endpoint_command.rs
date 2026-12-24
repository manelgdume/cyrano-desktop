use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::DeleteCustomEndpointCommandRequest;
use crate::response::DeleteCustomEndpointCommandResponse;
use cyrano_application::request::DeleteCustomEndpointUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::DeleteCustomEndpointUseCase;
use tauri::State;

#[tauri::command]
pub async fn delete_custom_endpoint_command(
    delete_custom_endpoint: State<'_, DeleteCustomEndpointUseCase>,
    request: DeleteCustomEndpointCommandRequest,
) -> Result<DeleteCustomEndpointCommandResponse, IpcError> {
    let response = delete_custom_endpoint
        .execute(DeleteCustomEndpointUseCaseRequest {
            id: parse_id(&request.endpoint_id, "endpoint")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "delete_custom_endpoint_command_tests.rs"]
mod tests;
