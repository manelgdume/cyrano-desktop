use super::tool_call_row::ToolCallRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{AgentRunId, SessionId, ToolCall};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::ToolCallRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqliteToolCallRepository`] needs.
pub struct SqliteToolCallRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Tool calls, oldest first.
pub struct SqliteToolCallRepository {
    deps: SqliteToolCallRepositoryDeps,
}

impl SqliteToolCallRepository {
    pub fn new(deps: SqliteToolCallRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ToolCallRepository for SqliteToolCallRepository {
    async fn save(&self, call: &ToolCall) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO tool_calls (id, session_id, run_id, tool_use_id, name, kind, input, output, status,
                                     meta, started_at, finished_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET output = excluded.output, status = excluded.status,
                meta = excluded.meta, finished_at = excluded.finished_at",
        )
        .bind(call.id.to_string())
        .bind(call.session_id.to_string())
        .bind(call.run_id.to_string())
        .bind(&call.tool_use_id)
        .bind(&call.name)
        .bind(call.kind.as_str())
        .bind(SqliteValue::from_parts(&call.input)?)
        .bind(&call.output)
        .bind(call.status.as_str())
        .bind(SqliteValue::from_parts(&call.meta)?)
        .bind(SqliteValue::from_time(call.started_at))
        .bind(call.finished_at.map(SqliteValue::from_time));
        self.deps.database.execute(statement).await
    }

    async fn list_by_session(&self, session_id: SessionId) -> StorageResult<Vec<ToolCall>> {
        let sql = format!(
            "SELECT {} FROM tool_calls WHERE session_id = ? ORDER BY started_at, rowid",
            ToolCallRow::COLUMNS
        );
        let query = sqlx::query_as::<_, ToolCallRow>(AssertSqlSafe(sql)).bind(session_id.to_string());
        self.deps.database.list(query).await
    }

    async fn list_by_run(&self, run_id: AgentRunId) -> StorageResult<Vec<ToolCall>> {
        let sql = format!(
            "SELECT {} FROM tool_calls WHERE run_id = ? ORDER BY started_at, rowid",
            ToolCallRow::COLUMNS
        );
        let query = sqlx::query_as::<_, ToolCallRow>(AssertSqlSafe(sql)).bind(run_id.to_string());
        self.deps.database.list(query).await
    }
}

#[cfg(test)]
#[path = "sqlite_tool_call_repository_tests.rs"]
mod tests;
