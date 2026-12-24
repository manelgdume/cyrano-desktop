use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::StartAgentSessionCommandRequest;
use crate::response::StartAgentSessionCommandResponse;
use cyrano_application::request::StartAgentSessionUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::sessions::StartAgentSessionUseCase;
use tauri::State;

#[tauri::command]
pub async fn start_agent_session_command(
    start_agent_session: State<'_, StartAgentSessionUseCase>,
    request: StartAgentSessionCommandRequest,
) -> Result<StartAgentSessionCommandResponse, IpcError> {
    let response = start_agent_session
        .execute(StartAgentSessionUseCaseRequest {
            project_id: parse_id(&request.project_id, "project")?,
            title: request.title,
            base_branch: request.base_branch,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "start_agent_session_command_tests.rs"]
mod tests;
