//! A row of the `plugins` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct PluginRow {
    id: String,
    name: String,
    description: String,
    spec: String,
    enabled: bool,
    source: Option<String>,
    created_at: i64,
}

impl PluginRow {
    pub(super) const COLUMNS: &str = "id, name, description, spec, enabled, source, created_at";
}

impl TryFrom<PluginRow> for Plugin {
    type Error = StorageError;

    fn try_from(row: PluginRow) -> StorageResult<Self> {
        Ok(Self {
            id: PluginId(SqliteValue::to_id(&row.id)?),
            name: row.name,
            description: row.description,
            spec: SqliteValue::to_parts(&row.spec)?,
            enabled: row.enabled,
            source: row.source,
            created_at: SqliteValue::to_time(row.created_at)?,
        })
    }
}
