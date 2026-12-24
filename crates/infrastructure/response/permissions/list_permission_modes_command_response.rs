use crate::response::PermissionModeInfoResponse;
use cyrano_application::response::ListPermissionModesUseCaseResponse;

/// Output of [`list_permission_modes_command`](crate::commands::permissions::list_permission_modes_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListPermissionModesCommandResponse {
    pub modes: Vec<PermissionModeInfoResponse>,
}

impl From<ListPermissionModesUseCaseResponse> for ListPermissionModesCommandResponse {
    fn from(response: ListPermissionModesUseCaseResponse) -> Self {
        Self {
            modes: response.modes.into_iter().map(Into::into).collect(),
        }
    }
}
