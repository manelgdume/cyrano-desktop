use crate::ipc::IpcError;
use crate::request::{parse_id, UpdateSkillCommandRequest};
use cyrano_application::request::UpdateSkillUseCaseRequest;
#[cfg_attr(test, mockall_double::double)]
use cyrano_application::use_cases::plugins::UpdateSkillUseCase;
use tauri::State;

#[tauri::command]
pub async fn update_skill_command(
    update_skill: State<'_, UpdateSkillUseCase>,
    request: UpdateSkillCommandRequest,
) -> Result<(), IpcError> {
    Ok(update_skill
        .execute(UpdateSkillUseCaseRequest {
            id: parse_id(&request.plugin_id, "plugin")?,
            name: request.name,
            description: request.description,
            content: request.content,
            applies: request.applies.into(),
        })
        .await?)
}

#[cfg(test)]
#[path = "update_skill_command_tests.rs"]
mod tests;
