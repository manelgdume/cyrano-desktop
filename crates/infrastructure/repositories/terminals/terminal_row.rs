//! A row of the `terminals` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{ProjectId, Terminal, TerminalId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct TerminalRow {
    id: String,
    project_id: String,
    title: String,
    branch: Option<String>,
    cwd: String,
    created_at: i64,
}

impl TerminalRow {
    pub(super) const COLUMNS: &str = "id, project_id, title, branch, cwd, created_at";
}

impl TryFrom<TerminalRow> for Terminal {
    type Error = StorageError;

    fn try_from(row: TerminalRow) -> StorageResult<Self> {
        Ok(Self {
            id: TerminalId(SqliteValue::to_id(&row.id)?),
            project_id: ProjectId(SqliteValue::to_id(&row.project_id)?),
            title: row.title,
            branch: row.branch,
            cwd: row.cwd,
            created_at: SqliteValue::to_time(row.created_at)?,
        })
    }
}
