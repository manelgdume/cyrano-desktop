use cyrano_application::response::GetAppInfoUseCaseResponse;

/// Output of [`get_app_info_command`](crate::commands::system::get_app_info_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetAppInfoCommandResponse {
    pub name: String,
    pub version: String,
    pub license: String,
}

impl From<GetAppInfoUseCaseResponse> for GetAppInfoCommandResponse {
    fn from(response: GetAppInfoUseCaseResponse) -> Self {
        Self {
            name: response.name,
            version: response.version,
            license: response.license,
        }
    }
}
