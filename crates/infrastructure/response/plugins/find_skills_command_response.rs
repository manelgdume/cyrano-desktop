use crate::response::FoundSkillResponse;
use cyrano_application::response::FindSkillsUseCaseResponse;

/// Output of [`find_skills_command`](crate::commands::plugins::find_skills_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FindSkillsCommandResponse {
    pub skills: Vec<FoundSkillResponse>,
}

impl From<FindSkillsUseCaseResponse> for FindSkillsCommandResponse {
    fn from(response: FindSkillsUseCaseResponse) -> Self {
        Self {
            skills: response.skills.into_iter().map(Into::into).collect(),
        }
    }
}
