/// Input of [`delete_permission_rule_command`](crate::commands::permissions::delete_permission_rule_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeletePermissionRuleCommandRequest {
    pub rule_id: String,
}
