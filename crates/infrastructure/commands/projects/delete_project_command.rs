use crate::ipc::IpcError;
use crate::request::parse_id;
use crate::request::DeleteProjectCommandRequest;
use cyrano_application::request::DeleteProjectUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::projects::DeleteProjectUseCase;
use tauri::State;

#[tauri::command]
pub async fn delete_project_command(
    delete_project: State<'_, DeleteProjectUseCase>,
    request: DeleteProjectCommandRequest,
) -> Result<(), IpcError> {
    delete_project
        .execute(DeleteProjectUseCaseRequest {
            id: parse_id(&request.project_id, "project")?,
        })
        .await?;
    Ok(())
}

#[cfg(test)]
#[path = "delete_project_command_tests.rs"]
mod tests;
