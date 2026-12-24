use crate::ipc::IpcError;
use crate::request::GetUsageCommandRequest;
use crate::response::GetUsageCommandResponse;
use cyrano_application::request::GetUsageUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::usage::GetUsageUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_usage_command(
    get_usage: State<'_, GetUsageUseCase>,
    request: GetUsageCommandRequest,
) -> Result<GetUsageCommandResponse, IpcError> {
    let response = get_usage
        .execute(GetUsageUseCaseRequest {
            period: request.period.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_usage_command_tests.rs"]
mod tests;
