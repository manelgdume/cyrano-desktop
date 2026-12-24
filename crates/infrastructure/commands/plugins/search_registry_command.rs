use crate::ipc::IpcError;
use crate::request::SearchRegistryCommandRequest;
use crate::response::SearchRegistryCommandResponse;
use cyrano_application::request::SearchRegistryUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::SearchRegistryUseCase;
use tauri::State;

#[tauri::command]
pub async fn search_registry_command(
    search_registry: State<'_, SearchRegistryUseCase>,
    request: SearchRegistryCommandRequest,
) -> Result<SearchRegistryCommandResponse, IpcError> {
    let response = search_registry
        .execute(SearchRegistryUseCaseRequest {
            search: request.search,
            cursor: request.cursor,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "search_registry_command_tests.rs"]
mod tests;
