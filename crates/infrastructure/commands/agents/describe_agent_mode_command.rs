use crate::ipc::IpcError;
use crate::request::DescribeAgentModeCommandRequest;
use crate::response::DescribeAgentModeCommandResponse;
use cyrano_application::request::DescribeAgentModeUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::agents::DescribeAgentModeUseCase;
use tauri::State;

#[tauri::command]
pub async fn describe_agent_mode_command(
    describe_agent_mode: State<'_, DescribeAgentModeUseCase>,
    request: DescribeAgentModeCommandRequest,
) -> Result<DescribeAgentModeCommandResponse, IpcError> {
    let response = describe_agent_mode
        .execute(DescribeAgentModeUseCaseRequest {
            agent_mode: request.agent_mode.into(),
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "describe_agent_mode_command_tests.rs"]
mod tests;
