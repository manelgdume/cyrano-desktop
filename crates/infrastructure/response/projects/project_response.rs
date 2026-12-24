use crate::response::rfc3339;
use cyrano_domain::entities::Project;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResponse {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub created_at: String,
}

impl From<Project> for ProjectResponse {
    fn from(project: Project) -> Self {
        Self {
            id: project.id.to_string(),
            name: project.name,
            root_path: project.root_path,
            created_at: rfc3339(project.created_at),
        }
    }
}
