use cyrano_domain::value_objects::PermissionMode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum PermissionModeRequest {
    AlwaysAsk,
    Allowlist,
    NeverAsk,
}

impl From<PermissionModeRequest> for PermissionMode {
    fn from(mode: PermissionModeRequest) -> Self {
        match mode {
            PermissionModeRequest::AlwaysAsk => Self::AlwaysAsk,
            PermissionModeRequest::Allowlist => Self::Allowlist,
            PermissionModeRequest::NeverAsk => Self::NeverAsk,
        }
    }
}
