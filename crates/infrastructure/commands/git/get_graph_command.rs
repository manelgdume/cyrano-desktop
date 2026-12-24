use super::target;
use crate::ipc::IpcError;
use crate::request::GetGraphCommandRequest;
use crate::response::GetGraphCommandResponse;
use cyrano_application::request::GetGraphUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::GetGraphUseCase;
use tauri::State;

#[tauri::command]
pub async fn get_graph_command(
    get_graph: State<'_, GetGraphUseCase>,
    request: GetGraphCommandRequest,
) -> Result<GetGraphCommandResponse, IpcError> {
    let response = get_graph
        .execute(GetGraphUseCaseRequest {
            target: target(&request.project_id, request.session_id.as_deref())?,
            limit: request.limit as usize,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "get_graph_command_tests.rs"]
mod tests;
