use cyrano_domain::value_objects::PermissionMode;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum PermissionModeResponse {
    AlwaysAsk,
    Allowlist,
    NeverAsk,
}

impl From<PermissionMode> for PermissionModeResponse {
    fn from(mode: PermissionMode) -> Self {
        match mode {
            PermissionMode::AlwaysAsk => Self::AlwaysAsk,
            PermissionMode::Allowlist => Self::Allowlist,
            PermissionMode::NeverAsk => Self::NeverAsk,
        }
    }
}
