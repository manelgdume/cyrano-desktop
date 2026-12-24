use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::ArchiveSessionCommandRequest;
use cyrano_application::request::ArchiveSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::ArchiveSessionUseCase;
use tauri::State;

#[tauri::command]
pub async fn archive_session_command(
    archive_session: State<'_, ArchiveSessionUseCase>,
    request: ArchiveSessionCommandRequest,
) -> Result<(), IpcError> {
    archive_session
        .execute(ArchiveSessionUseCaseRequest {
            id: parse_id(&request.session_id, "session")?,
        })
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "archive_session_command_tests.rs"]
mod tests;
