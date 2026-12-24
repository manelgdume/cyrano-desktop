use cyrano_application::response::FoundSkill;
use serde::Serialize;

/// A skill of a repository or a folder.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FoundSkillResponse {
    /// The source its plugin will have.
    pub id: String,
    /// Its folder, to install it.
    pub path: String,
    pub name: String,
    pub description: String,
    pub files: Vec<String>,
}

impl From<FoundSkill> for FoundSkillResponse {
    fn from(skill: FoundSkill) -> Self {
        let package = skill.package;
        Self {
            id: skill.id,
            path: package.path,
            name: package.name,
            description: package.description,
            files: package.files.into_iter().map(|file| file.path).collect(),
        }
    }
}
