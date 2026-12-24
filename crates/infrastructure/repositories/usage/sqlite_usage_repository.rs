use super::usage_total_row::{ModelUsageRow, SessionUsageRow, UsageTotalRow};
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{ModelUsage, SessionUsage, UsageEntry};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::UsageRepository;
use cyrano_domain::value_objects::Cost;
use sqlx::AssertSqlSafe;
use std::sync::Arc;
use time::OffsetDateTime;

/// What [`SqliteUsageRepository`] needs.
pub struct SqliteUsageRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// The usage ledger.
pub struct SqliteUsageRepository {
    deps: SqliteUsageRepositoryDeps,
}

impl SqliteUsageRepository {
    pub fn new(deps: SqliteUsageRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl UsageRepository for SqliteUsageRepository {
    async fn create(&self, entry: &UsageEntry) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO usage_entries (id, created_at, session_id, provider, model_id, input_tokens,
                output_tokens, cache_read_tokens, cache_write_tokens, charge, cost)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(entry.id.to_string())
        .bind(SqliteValue::from_time(entry.created_at))
        .bind(entry.session_id.to_string())
        .bind(&entry.model.provider)
        .bind(&entry.model.model_id)
        .bind(entry.usage.input_tokens as i64)
        .bind(entry.usage.output_tokens as i64)
        .bind(entry.usage.cache_read_tokens as i64)
        .bind(entry.usage.cache_write_tokens as i64)
        .bind(entry.charge.as_str())
        .bind(entry.charge.cost().map(|cost: Cost| cost.picodollars() as i64));
        self.deps.database.execute(statement).await
    }

    async fn sum_by_model(&self, since: Option<OffsetDateTime>) -> StorageResult<Vec<ModelUsage>> {
        let sql = format!(
            "SELECT provider, model_id, {} FROM usage_entries
             WHERE ?1 IS NULL OR created_at >= ?1
             GROUP BY provider, model_id
             ORDER BY {}, provider, model_id",
            UsageTotalRow::COLUMNS,
            UsageTotalRow::MOST_EXPENSIVE_FIRST,
        );
        let query =
            sqlx::query_as::<_, ModelUsageRow>(AssertSqlSafe(sql)).bind(since.map(SqliteValue::from_time));
        self.deps.database.list(query).await
    }

    /// The deleted sessions have no row to join, so they make a single group.
    async fn sum_by_session(&self, since: Option<OffsetDateTime>) -> StorageResult<Vec<SessionUsage>> {
        let sql = format!(
            "SELECT sessions.id AS id, sessions.title AS title, projects.name AS project, {}
             FROM usage_entries
             LEFT JOIN sessions ON sessions.id = usage_entries.session_id
             LEFT JOIN projects ON projects.id = sessions.project_id
             WHERE ?1 IS NULL OR usage_entries.created_at >= ?1
             GROUP BY sessions.id
             ORDER BY {}, sessions.id",
            UsageTotalRow::COLUMNS,
            UsageTotalRow::MOST_EXPENSIVE_FIRST,
        );
        let query =
            sqlx::query_as::<_, SessionUsageRow>(AssertSqlSafe(sql)).bind(since.map(SqliteValue::from_time));
        self.deps.database.list(query).await
    }
}

#[cfg(test)]
#[path = "sqlite_usage_repository_tests.rs"]
mod tests;
