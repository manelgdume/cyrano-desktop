use super::target;
use crate::ipc::IpcError;
use crate::request::ChangeFilesCommandRequest;
use crate::request::StageActionRequest;
use crate::response::ChangeFilesCommandResponse;
use cyrano_application::request::ChangeFilesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ChangeFilesUseCase;
use cyrano_application::use_cases::git::StageAction;
use tauri::State;

#[tauri::command]
pub async fn change_files_command(
    change_files: State<'_, ChangeFilesUseCase>,
    request: ChangeFilesCommandRequest,
) -> Result<ChangeFilesCommandResponse, IpcError> {
    let action = match request.action {
        StageActionRequest::Stage => StageAction::Stage,
        StageActionRequest::Unstage => StageAction::Unstage,
        StageActionRequest::Discard => StageAction::Discard,
    };
    let response = change_files
        .execute(ChangeFilesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            action,
            paths: request.paths,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "change_files_command_tests.rs"]
mod tests;
