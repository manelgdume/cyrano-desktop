use crate::ipc::IpcError;
use crate::request::FindSkillsCommandRequest;
use crate::response::FindSkillsCommandResponse;
use cyrano_application::request::FindSkillsUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::FindSkillsUseCase;
use tauri::State;

#[tauri::command]
pub async fn find_skills_command(
    find_skills: State<'_, FindSkillsUseCase>,
    request: FindSkillsCommandRequest,
) -> Result<FindSkillsCommandResponse, IpcError> {
    let response = find_skills
        .execute(FindSkillsUseCaseRequest {
            source: request.source,
        })
        .await?;
    Ok(response.into())
}

#[cfg(test)]
#[path = "find_skills_command_tests.rs"]
mod tests;
