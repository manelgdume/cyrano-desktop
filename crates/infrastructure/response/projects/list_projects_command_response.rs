use crate::response::ProjectResponse;
use cyrano_application::response::ListProjectsUseCaseResponse;

/// Output of [`list_projects_command`](crate::commands::projects::list_projects_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListProjectsCommandResponse {
    pub projects: Vec<ProjectResponse>,
}

impl From<ListProjectsUseCaseResponse> for ListProjectsCommandResponse {
    fn from(response: ListProjectsUseCaseResponse) -> Self {
        Self {
            projects: response.projects.into_iter().map(Into::into).collect(),
        }
    }
}
