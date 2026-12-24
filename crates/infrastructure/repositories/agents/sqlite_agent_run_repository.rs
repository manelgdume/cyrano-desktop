use super::agent_run_row::AgentRunRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use crate::repositories::sessions::message_row::MessageRow;
use async_trait::async_trait;
use cyrano_domain::entities::{AgentRun, AgentRunId, Message, SessionId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::AgentRunRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqliteAgentRunRepository`] needs.
pub struct SqliteAgentRunRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Agent runs, in the order they were added.
pub struct SqliteAgentRunRepository {
    deps: SqliteAgentRunRepositoryDeps,
}

impl SqliteAgentRunRepository {
    /// The states of a run that has not ended, as the index `agent_runs_active` has them.
    const ACTIVE: &str = "state IN ('queued', 'running', 'needs_permission')";

    pub fn new(deps: SqliteAgentRunRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl AgentRunRepository for SqliteAgentRunRepository {
    async fn create(&self, run: &AgentRun, prompt: &Message) -> StorageResult<()> {
        let insert = sqlx::query(
            "INSERT INTO agent_runs (id, session_id, prompt_id, state, detail, context_tokens,
                                     created_at, started_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(run.id.to_string())
        .bind(run.session_id.to_string())
        .bind(run.prompt_id.to_string())
        .bind(AgentRunRow::state_name(&run.state))
        .bind(AgentRunRow::detail(&run.state).map(str::to_string))
        .bind(run.context_tokens as i64)
        .bind(SqliteValue::from_time(run.created_at))
        .bind(run.started_at.map(SqliteValue::from_time))
        .bind(SqliteValue::from_time(run.updated_at));
        self.deps
            .database
            .execute_together([MessageRow::insert(prompt)?, insert])
            .await
    }

    async fn update(&self, run: &AgentRun) -> StorageResult<()> {
        let statement = sqlx::query(
            "UPDATE agent_runs SET state = ?, detail = ?, context_tokens = ?, started_at = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(AgentRunRow::state_name(&run.state))
        .bind(AgentRunRow::detail(&run.state))
        .bind(run.context_tokens as i64)
        .bind(run.started_at.map(SqliteValue::from_time))
        .bind(SqliteValue::from_time(run.updated_at))
        .bind(run.id.to_string());
        self.deps.database.execute(statement).await
    }

    async fn get(&self, id: AgentRunId) -> StorageResult<Option<AgentRun>> {
        let sql = format!("SELECT {} FROM agent_runs WHERE id = ?", AgentRunRow::COLUMNS);
        let query = sqlx::query_as::<_, AgentRunRow>(AssertSqlSafe(sql)).bind(id.to_string());
        self.deps.database.get(query).await
    }

    async fn get_last(&self, session_id: SessionId) -> StorageResult<Option<AgentRun>> {
        let sql = format!(
            "SELECT {} FROM agent_runs WHERE session_id = ? ORDER BY seq DESC LIMIT 1",
            AgentRunRow::COLUMNS
        );
        let query = sqlx::query_as::<_, AgentRunRow>(AssertSqlSafe(sql)).bind(session_id.to_string());
        self.deps.database.get(query).await
    }

    async fn list_by_session(&self, session_id: SessionId) -> StorageResult<Vec<AgentRun>> {
        let sql = format!(
            "SELECT {} FROM agent_runs WHERE session_id = ? ORDER BY seq",
            AgentRunRow::COLUMNS
        );
        let query = sqlx::query_as::<_, AgentRunRow>(AssertSqlSafe(sql)).bind(session_id.to_string());
        self.deps.database.list(query).await
    }

    async fn list_last(&self) -> StorageResult<Vec<AgentRun>> {
        let sql = format!(
            "SELECT {} FROM agent_runs WHERE seq IN (
                SELECT MAX(run.seq) FROM agent_runs run
                JOIN sessions ON sessions.id = run.session_id AND sessions.archived = 0
                    AND sessions.parent_id IS NULL
                GROUP BY run.session_id
             ) ORDER BY seq",
            AgentRunRow::COLUMNS
        );
        self.deps
            .database
            .list(sqlx::query_as::<_, AgentRunRow>(AssertSqlSafe(sql)))
            .await
    }

    async fn list_active(&self) -> StorageResult<Vec<AgentRun>> {
        let sql = format!(
            "SELECT {} FROM agent_runs WHERE {} ORDER BY seq",
            AgentRunRow::COLUMNS,
            Self::ACTIVE
        );
        self.deps
            .database
            .list(sqlx::query_as::<_, AgentRunRow>(AssertSqlSafe(sql)))
            .await
    }
}

#[cfg(test)]
#[path = "sqlite_agent_run_repository_tests.rs"]
mod tests;
