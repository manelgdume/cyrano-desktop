use crate::ipc::IpcError;
use crate::response::ListGitOutputCommandResponse;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::git::ListGitOutputUseCase;
use tauri::State;

#[tauri::command]
pub async fn list_git_output_command(
    list_git_output: State<'_, ListGitOutputUseCase>,
) -> Result<ListGitOutputCommandResponse, IpcError> {
    let response = list_git_output.execute().await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "list_git_output_command_tests.rs"]
mod tests;
