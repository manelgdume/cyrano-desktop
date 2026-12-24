use super::terminal_row::TerminalRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{ProjectId, Terminal, TerminalId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::TerminalRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqliteTerminalRepository`] needs.
pub struct SqliteTerminalRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Terminal tabs, oldest first.
pub struct SqliteTerminalRepository {
    deps: SqliteTerminalRepositoryDeps,
}

impl SqliteTerminalRepository {
    pub fn new(deps: SqliteTerminalRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl TerminalRepository for SqliteTerminalRepository {
    async fn create(&self, terminal: &Terminal) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO terminals (id, project_id, title, branch, cwd, created_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(terminal.id.to_string())
        .bind(terminal.project_id.to_string())
        .bind(&terminal.title)
        .bind(&terminal.branch)
        .bind(&terminal.cwd)
        .bind(SqliteValue::from_time(terminal.created_at));
        self.deps.database.execute(statement).await
    }

    async fn get(&self, id: TerminalId) -> StorageResult<Option<Terminal>> {
        let sql = format!("SELECT {} FROM terminals WHERE id = ?", TerminalRow::COLUMNS);
        let query = sqlx::query_as::<_, TerminalRow>(AssertSqlSafe(sql)).bind(id.to_string());
        self.deps.database.get(query).await
    }

    async fn list(&self) -> StorageResult<Vec<Terminal>> {
        let sql = format!(
            "SELECT {} FROM terminals ORDER BY created_at, id",
            TerminalRow::COLUMNS
        );
        self.deps
            .database
            .list(sqlx::query_as::<_, TerminalRow>(AssertSqlSafe(sql)))
            .await
    }

    async fn list_by_project(&self, project_id: ProjectId) -> StorageResult<Vec<Terminal>> {
        let sql = format!(
            "SELECT {} FROM terminals WHERE project_id = ? ORDER BY created_at, id",
            TerminalRow::COLUMNS
        );
        let query = sqlx::query_as::<_, TerminalRow>(AssertSqlSafe(sql)).bind(project_id.to_string());
        self.deps.database.list(query).await
    }

    async fn delete(&self, id: TerminalId) -> StorageResult<()> {
        let statement = sqlx::query("DELETE FROM terminals WHERE id = ?").bind(id.to_string());
        self.deps.database.execute(statement).await
    }
}

#[cfg(test)]
#[path = "sqlite_terminal_repository_tests.rs"]
mod tests;
