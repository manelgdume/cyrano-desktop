use super::target;
use crate::ipc::IpcError;
use crate::request::UndoCommitCommandRequest;
use crate::response::UndoCommitCommandResponse;
use cyrano_application::request::UndoCommitUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::UndoCommitUseCase;
use tauri::State;

#[tauri::command]
pub async fn undo_commit_command(
    undo_commit: State<'_, UndoCommitUseCase>,
    request: UndoCommitCommandRequest,
) -> Result<UndoCommitCommandResponse, IpcError> {
    let response = undo_commit
        .execute(UndoCommitUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "undo_commit_command_tests.rs"]
mod tests;
