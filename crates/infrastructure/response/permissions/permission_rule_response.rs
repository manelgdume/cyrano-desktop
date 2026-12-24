use crate::response::rfc3339;
use cyrano_domain::entities::PermissionRule;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRuleResponse {
    pub id: String,
    pub tool: String,
    pub pattern: Option<String>,
    pub created_at: String,
}

impl From<PermissionRule> for PermissionRuleResponse {
    fn from(rule: PermissionRule) -> Self {
        Self {
            id: rule.id.to_string(),
            tool: rule.tool,
            pattern: rule.pattern,
            created_at: rfc3339(rule.created_at),
        }
    }
}
