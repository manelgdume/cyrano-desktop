use cyrano_domain::value_objects::PermissionDecision;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum PermissionDecisionRequest {
    Allow,
    AlwaysAllow,
    Deny,
}

impl From<PermissionDecisionRequest> for PermissionDecision {
    fn from(decision: PermissionDecisionRequest) -> Self {
        match decision {
            PermissionDecisionRequest::Allow => Self::Allow,
            PermissionDecisionRequest::AlwaysAllow => Self::AlwaysAllow,
            PermissionDecisionRequest::Deny => Self::Deny,
        }
    }
}
