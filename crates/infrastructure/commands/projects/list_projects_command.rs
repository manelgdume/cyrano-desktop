use crate::ipc::IpcError;
use crate::response::ListProjectsCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::projects::ListProjectsUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_projects_command(
    list_projects: State<'_, ListProjectsUseCase>,
) -> Result<ListProjectsCommandResponse, IpcError> {
    let response = list_projects.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_projects_command_tests.rs"]
mod tests;
