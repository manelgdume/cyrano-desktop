use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::SendMessageCommandRequest;
use crate::response::SendMessageCommandResponse;
use cyrano_application::request::SendMessageUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::SendMessageUseCase;
use tauri::State;

#[tauri::command]
pub async fn send_message_command(
    send_message: State<'_, SendMessageUseCase>,
    request: SendMessageCommandRequest,
) -> Result<SendMessageCommandResponse, IpcError> {
    let response = send_message
        .execute(SendMessageUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
            text: request.text,
            attachments: request
                .attachments
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "send_message_command_tests.rs"]
mod tests;
