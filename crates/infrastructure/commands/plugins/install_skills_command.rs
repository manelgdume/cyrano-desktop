use crate::ipc::IpcError;
use crate::request::InstallSkillsCommandRequest;
use cyrano_application::request::InstallSkillsUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::InstallSkillsUseCase;
use tauri::State;

#[tauri::command]
pub async fn install_skills_command(
    install_skills: State<'_, InstallSkillsUseCase>,
    request: InstallSkillsCommandRequest,
) -> Result<(), IpcError> {
    Ok(install_skills
        .execute(InstallSkillsUseCaseRequest {
            source: request.source,
            paths: request.paths,
        })
        .await?)
}

#[cfg(test)]
#[path = "install_skills_command_tests.rs"]
mod tests;
