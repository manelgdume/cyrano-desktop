use crate::ipc::IpcError;
use crate::request::SearchSessionsCommandRequest;
use crate::response::SearchSessionsCommandResponse;
use cyrano_application::request::SearchSessionsUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::SearchSessionsUseCase;
use tauri::State;

#[tauri::command]
pub async fn search_sessions_command(
    search_sessions: State<'_, SearchSessionsUseCase>,
    request: SearchSessionsCommandRequest,
) -> Result<SearchSessionsCommandResponse, IpcError> {
    let response = search_sessions
        .execute(SearchSessionsUseCaseRequest {
            query: &request.query,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "search_sessions_command_tests.rs"]
mod tests;
