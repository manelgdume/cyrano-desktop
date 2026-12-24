use crate::response::PermissionModeResponse;
use cyrano_application::response::PermissionModeInfo;

/// One permission mode and what it means.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PermissionModeInfoResponse {
    pub mode: PermissionModeResponse,
    pub label: String,
    /// What it means for the user.
    pub description: String,
    /// What the agent is told.
    pub instructions: String,
    /// Lets the agent act with nobody watching.
    pub risky: bool,
}

impl From<PermissionModeInfo> for PermissionModeInfoResponse {
    fn from(info: PermissionModeInfo) -> Self {
        Self {
            mode: info.mode.into(),
            label: info.label.into(),
            description: info.description.into(),
            instructions: info.instructions.into(),
            risky: info.risky,
        }
    }
}
