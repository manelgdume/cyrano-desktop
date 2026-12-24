use crate::response::PermissionRuleResponse;
use cyrano_application::response::ListPermissionRulesUseCaseResponse;

/// Output of [`list_permission_rules_command`](crate::commands::permissions::list_permission_rules_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListPermissionRulesCommandResponse {
    pub rules: Vec<PermissionRuleResponse>,
}

impl From<ListPermissionRulesUseCaseResponse> for ListPermissionRulesCommandResponse {
    fn from(response: ListPermissionRulesUseCaseResponse) -> Self {
        Self {
            rules: response.rules.into_iter().map(Into::into).collect(),
        }
    }
}
