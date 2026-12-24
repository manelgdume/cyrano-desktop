use super::target;
use crate::ipc::IpcError;
use crate::request::ListTagsCommandRequest;
use crate::response::ListTagsCommandResponse;
use cyrano_application::request::ListTagsUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListTagsUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_tags_command(
    list_tags: State<'_, ListTagsUseCase>,
    request: ListTagsCommandRequest,
) -> Result<ListTagsCommandResponse, IpcError> {
    let response = list_tags
        .execute(ListTagsUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            remote: request.remote,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_tags_command_tests.rs"]
mod tests;
