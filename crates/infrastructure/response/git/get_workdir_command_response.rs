use cyrano_application::response::GetWorkdirUseCaseResponse;

/// Output of [`get_workdir_command`](crate::commands::git::get_workdir_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetWorkdirCommandResponse {
    pub dir: String,
}

impl From<GetWorkdirUseCaseResponse> for GetWorkdirCommandResponse {
    fn from(response: GetWorkdirUseCaseResponse) -> Self {
        Self { dir: response.dir }
    }
}
