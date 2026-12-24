use super::target;
use crate::ipc::IpcError;
use crate::request::CommitChangesCommandRequest;
use crate::response::CommitChangesCommandResponse;
use cyrano_application::request::CommitChangesUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::CommitChangesUseCase;
use tauri::State;

#[tauri::command]
pub async fn commit_changes_command(
    commit_changes: State<'_, CommitChangesUseCase>,
    request: CommitChangesCommandRequest,
) -> Result<CommitChangesCommandResponse, IpcError> {
    let response = commit_changes
        .execute(CommitChangesUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            message: request.message,
            all: request.all,
            amend: request.amend,
            signoff: request.signoff,
            push: request.push,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "commit_changes_command_tests.rs"]
mod tests;
