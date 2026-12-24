use crate::response::ProjectResponse;
use cyrano_application::response::CreateProjectUseCaseResponse;

/// Output of [`create_project_command`](crate::commands::projects::create_project_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectCommandResponse {
    pub project: ProjectResponse,
}

impl From<CreateProjectUseCaseResponse> for CreateProjectCommandResponse {
    fn from(response: CreateProjectUseCaseResponse) -> Self {
        Self {
            project: response.project.into(),
        }
    }
}
