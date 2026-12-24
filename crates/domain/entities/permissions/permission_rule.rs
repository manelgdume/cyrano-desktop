use crate::entities::PermissionRuleId;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// "Always allow", in every project. `pattern` narrows it: for `bash`, the command must start
/// with it (`cargo test`); for other tools it is ignored (the whole tool is allowed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRule {
    pub id: PermissionRuleId,
    pub tool: String,
    pub pattern: Option<String>,
    pub created_at: OffsetDateTime,
}
