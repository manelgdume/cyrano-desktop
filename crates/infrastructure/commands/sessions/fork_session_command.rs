use crate::ipc::IpcError;
use crate::request::ForkSessionCommandRequest;
use crate::request::{parse_id, parse_opt_id};
use crate::response::ForkSessionCommandResponse;
use cyrano_application::request::ForkSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::ForkSessionUseCase;
use tauri::State;

/// A new session with the conversation and files of another one.
#[tauri::command]
pub async fn fork_session_command(
    fork_session: State<'_, ForkSessionUseCase>,
    request: ForkSessionCommandRequest,
) -> Result<ForkSessionCommandResponse, IpcError> {
    let response = fork_session
        .execute(ForkSessionUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
            message_id: parse_opt_id(request.message_id.as_deref(), "message")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "fork_session_command_tests.rs"]
mod tests;
