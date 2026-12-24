use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::GetAttachmentCommandRequest;
use crate::response::GetAttachmentCommandResponse;
use cyrano_application::request::GetAttachmentUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::GetAttachmentUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_attachment_command(
    get_attachment: State<'_, GetAttachmentUseCase>,
    request: GetAttachmentCommandRequest,
) -> Result<GetAttachmentCommandResponse, IpcError> {
    let response = get_attachment
        .execute(GetAttachmentUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
            attachment_id: parse_id(&request.attachment_id, "attachment")?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_attachment_command_tests.rs"]
mod tests;
