//! A row of the `projects` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct ProjectRow {
    id: String,
    name: String,
    root_path: String,
    created_at: i64,
}

impl ProjectRow {
    pub(super) const COLUMNS: &str = "id, name, root_path, created_at";
}

impl TryFrom<ProjectRow> for Project {
    type Error = StorageError;

    fn try_from(row: ProjectRow) -> StorageResult<Self> {
        Ok(Self {
            id: ProjectId(SqliteValue::to_id(&row.id)?),
            name: row.name,
            root_path: row.root_path,
            created_at: SqliteValue::to_time(row.created_at)?,
        })
    }
}
