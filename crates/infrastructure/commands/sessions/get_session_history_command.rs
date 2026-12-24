use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::GetSessionHistoryCommandRequest;
use crate::response::GetSessionHistoryCommandResponse;
use cyrano_application::request::GetSessionHistoryUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::GetSessionHistoryUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_session_history_command(
    get_session_history: State<'_, GetSessionHistoryUseCase>,
    request: GetSessionHistoryCommandRequest,
) -> Result<GetSessionHistoryCommandResponse, IpcError> {
    let response = get_session_history
        .execute(GetSessionHistoryUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_session_history_command_tests.rs"]
mod tests;
