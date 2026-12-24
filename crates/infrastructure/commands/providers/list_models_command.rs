use crate::ipc::IpcError;
use crate::request::ListModelsCommandRequest;
use crate::response::ListModelsCommandResponse;
use cyrano_application::request::ListModelsUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::providers::ListModelsUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_models_command(
    list_models: State<'_, ListModelsUseCase>,
    request: ListModelsCommandRequest,
) -> Result<ListModelsCommandResponse, IpcError> {
    let response = list_models
        .execute(ListModelsUseCaseRequest {
            all: request.all,
            refresh: request.refresh,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_models_command_tests.rs"]
mod tests;
