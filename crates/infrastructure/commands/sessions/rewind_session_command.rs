use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::RewindSessionCommandRequest;
use crate::response::RewindSessionCommandResponse;
use cyrano_application::request::RewindSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::RewindSessionUseCase;
use tauri::State;

/// Back to before a prompt: its files are restored and the conversation is cut there.
#[tauri::command]
pub async fn rewind_session_command(
    rewind_session: State<'_, RewindSessionUseCase>,
    request: RewindSessionCommandRequest,
) -> Result<RewindSessionCommandResponse, IpcError> {
    let response = rewind_session
        .execute(RewindSessionUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
            message_id: parse_id(&request.message_id, "message")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "rewind_session_command_tests.rs"]
mod tests;
