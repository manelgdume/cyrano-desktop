//! A row of the `settings` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::Settings;
use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct SettingsRow {
    value: String,
}

impl SettingsRow {
    pub(super) const COLUMNS: &str = "value";
}

impl TryFrom<SettingsRow> for Settings {
    type Error = StorageError;

    fn try_from(row: SettingsRow) -> StorageResult<Self> {
        SqliteValue::to_parts(&row.value)
    }
}
