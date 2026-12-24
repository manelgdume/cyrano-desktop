use super::settings_row::SettingsRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::Settings;
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::SettingsRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqliteSettingsRepository`] needs.
pub struct SqliteSettingsRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// The settings as one JSON document. Unknown or missing fields fall back to defaults, so
/// adding a setting needs no migration.
pub struct SqliteSettingsRepository {
    deps: SqliteSettingsRepositoryDeps,
}

impl SqliteSettingsRepository {
    /// The table has a single row, under this key.
    const KEY: &str = "app";

    pub fn new(deps: SqliteSettingsRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl SettingsRepository for SqliteSettingsRepository {
    async fn save(&self, settings: &Settings) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO settings (key, value) VALUES (?, ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )
        .bind(Self::KEY)
        .bind(SqliteValue::from_parts(settings)?);
        self.deps.database.execute(statement).await
    }

    async fn get(&self) -> StorageResult<Settings> {
        let sql = format!("SELECT {} FROM settings WHERE key = ?", SettingsRow::COLUMNS);
        let query = sqlx::query_as::<_, SettingsRow>(AssertSqlSafe(sql)).bind(Self::KEY);
        Ok(self.deps.database.get(query).await?.unwrap_or_default())
    }
}

#[cfg(test)]
#[path = "sqlite_settings_repository_tests.rs"]
mod tests;
