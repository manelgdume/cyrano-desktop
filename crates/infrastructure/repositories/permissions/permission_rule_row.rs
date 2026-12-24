//! A row of the `permission_rules` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{PermissionRule, PermissionRuleId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct PermissionRuleRow {
    id: String,
    tool: String,
    pattern: Option<String>,
    created_at: i64,
}

impl PermissionRuleRow {
    pub(super) const COLUMNS: &str = "id, tool, pattern, created_at";
}

impl TryFrom<PermissionRuleRow> for PermissionRule {
    type Error = StorageError;

    fn try_from(row: PermissionRuleRow) -> StorageResult<Self> {
        Ok(Self {
            id: PermissionRuleId(SqliteValue::to_id(&row.id)?),
            tool: row.tool,
            pattern: row.pattern,
            created_at: SqliteValue::to_time(row.created_at)?,
        })
    }
}
