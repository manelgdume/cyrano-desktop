use crate::ipc::IpcError;
use crate::request::CreateProjectCommandRequest;
use crate::response::CreateProjectCommandResponse;
use cyrano_application::request::CreateProjectUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::projects::CreateProjectUseCase;
use tauri::State;

#[tauri::command]
pub async fn create_project_command(
    create_project: State<'_, CreateProjectUseCase>,
    request: CreateProjectCommandRequest,
) -> Result<CreateProjectCommandResponse, IpcError> {
    let response = create_project
        .execute(CreateProjectUseCaseRequest {
            root_path: &request.path,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "create_project_command_tests.rs"]
mod tests;
