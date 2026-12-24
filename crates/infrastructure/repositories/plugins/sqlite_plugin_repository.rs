use super::plugin_row::PluginRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{Plugin, PluginId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::PluginRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqlitePluginRepository`] needs.
pub struct SqlitePluginRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Installed plugins.
pub struct SqlitePluginRepository {
    deps: SqlitePluginRepositoryDeps,
}

impl SqlitePluginRepository {
    pub fn new(deps: SqlitePluginRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl PluginRepository for SqlitePluginRepository {
    async fn save(&self, plugin: &Plugin) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO plugins (id, name, description, spec, enabled, source, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, description = excluded.description,
                spec = excluded.spec, enabled = excluded.enabled, source = excluded.source",
        )
        .bind(plugin.id.to_string())
        .bind(&plugin.name)
        .bind(&plugin.description)
        .bind(SqliteValue::from_parts(&plugin.spec)?)
        .bind(plugin.enabled)
        .bind(&plugin.source)
        .bind(SqliteValue::from_time(plugin.created_at));
        self.deps.database.execute(statement).await
    }

    async fn list(&self) -> StorageResult<Vec<Plugin>> {
        let sql = format!(
            "SELECT {} FROM plugins ORDER BY created_at, id",
            PluginRow::COLUMNS
        );
        self.deps
            .database
            .list(sqlx::query_as::<_, PluginRow>(AssertSqlSafe(sql)))
            .await
    }

    async fn delete(&self, id: PluginId) -> StorageResult<()> {
        let statement = sqlx::query("DELETE FROM plugins WHERE id = ?").bind(id.to_string());
        self.deps.database.execute(statement).await
    }
}

#[cfg(test)]
#[path = "sqlite_plugin_repository_tests.rs"]
mod tests;
