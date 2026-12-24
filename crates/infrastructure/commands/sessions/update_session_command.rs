use crate::ipc::IpcError;
use crate::request::{parse_id, parse_model, ChangeRequest, UpdateSessionCommandRequest};
use crate::response::UpdateSessionCommandResponse;
use cyrano_application::request::UpdateSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::UpdateSessionUseCase;
use cyrano_domain::value_objects::SessionChanges;
use tauri::State;

/// Changes to a session; a field left out or `null` stays as it is.
#[tauri::command]
pub async fn update_session_command(
    update_session: State<'_, UpdateSessionUseCase>,
    request: UpdateSessionCommandRequest,
) -> Result<UpdateSessionCommandResponse, IpcError> {
    let changes = SessionChanges {
        title: request.title,
        model: ChangeRequest::into_change(request.model)
            .reset_if(String::is_empty)
            .try_map(|key| parse_model(&key))?,
        agent_mode: request.agent_mode.map(Into::into),
        effort: ChangeRequest::into_change(request.effort).map(Into::into),
        fast: request.fast,
        compact_at: ChangeRequest::into_change(request.compact_at)
            .reset_if(|tokens| *tokens == 0)
            .map(u64::from),
        base_branch: ChangeRequest::into_change(request.base_branch).reset_if(String::is_empty),
        ..SessionChanges::default()
    };
    let response = update_session
        .execute(UpdateSessionUseCaseRequest {
            session_id: parse_id(&request.session_id, "session")?,
            changes,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "update_session_command_tests.rs"]
mod tests;
