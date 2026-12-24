use super::session_row::SessionRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{Session, SessionId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::SessionRepository;
use cyrano_domain::value_objects::{AgentMode, Change, Effort, SessionChanges};
use sqlx::AssertSqlSafe;
use sqlx::{Encode, QueryBuilder, Sqlite, Type};
use std::sync::Arc;
use time::OffsetDateTime;

/// What [`SqliteSessionRepository`] needs.
pub struct SqliteSessionRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Sessions. Their messages, tool calls, plugin overrides and subagents go with them (`ON DELETE CASCADE`).
pub struct SqliteSessionRepository {
    deps: SqliteSessionRepositoryDeps,
}

impl SqliteSessionRepository {
    pub fn new(deps: SqliteSessionRepositoryDeps) -> Self {
        Self { deps }
    }

    /// Oldest first.
    async fn list(&self, archived: bool) -> StorageResult<Vec<Session>> {
        let sql = format!(
            "SELECT {} FROM sessions WHERE archived = ? AND parent_id IS NULL ORDER BY created_at, id",
            SessionRow::COLUMNS
        );
        let query = sqlx::query_as::<_, SessionRow>(AssertSqlSafe(sql)).bind(archived);
        self.deps.database.list(query).await
    }

    /// Adds a column to an `UPDATE`, unless it keeps its value.
    fn set<'q, Value>(statement: &mut QueryBuilder<Sqlite>, column: &str, change: Change<Value>)
    where
        Value: Encode<'q, Sqlite> + Type<Sqlite> + 'q,
    {
        match change {
            Change::Keep => {}
            Change::Reset => {
                statement.push(format!(", {column} = NULL"));
            }
            Change::Set(value) => {
                statement.push(format!(", {column} = ")).push_bind(value);
            }
        }
    }

    /// A `LIKE` pattern in which `%` and `_` stand for themselves.
    fn containing(text: &str) -> String {
        let escaped = text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        format!("%{escaped}%")
    }
}

#[async_trait]
impl SessionRepository for SqliteSessionRepository {
    async fn create(&self, session: &Session) -> StorageResult<()> {
        let model = session.model.as_ref();
        let statement = sqlx::query(
            "INSERT INTO sessions (id, project_id, title, branch, worktree_path,
                                   model_provider, model_id, archived, created_at, updated_at,
                                   effort, fast, compact_at, agent_mode, base_branch,
                                   parent_id, parent_call_id)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(session.id.to_string())
        .bind(session.project_id.to_string())
        .bind(&session.title)
        .bind(&session.branch)
        .bind(&session.worktree_path)
        .bind(model.map(|model| &model.provider))
        .bind(model.map(|model| &model.model_id))
        .bind(session.archived)
        .bind(SqliteValue::from_time(session.created_at))
        .bind(SqliteValue::from_time(session.updated_at))
        .bind(session.effort.map(Effort::as_str))
        .bind(session.fast)
        .bind(session.compact_at.map(|tokens| tokens as i64))
        .bind(session.agent_mode.as_str())
        .bind(&session.base_branch)
        .bind(session.parent_id.map(|id| id.to_string()))
        // A subagent goes with the call that started it, whose id it has.
        .bind(session.parent_id.map(|_| session.id.to_string()));
        self.deps.database.execute(statement).await
    }

    async fn update(
        &self,
        id: SessionId,
        changes: SessionChanges,
        updated_at: OffsetDateTime,
    ) -> StorageResult<Option<Session>> {
        let SessionChanges {
            title,
            branch,
            base_branch,
            worktree_path,
            agent_mode,
            model,
            effort,
            fast,
            compact_at,
            archived,
        } = changes;
        let mut statement = QueryBuilder::new("UPDATE sessions SET updated_at = ");
        statement.push_bind(SqliteValue::from_time(updated_at));
        Self::set(&mut statement, "title", Change::set_or_keep(title));
        Self::set(&mut statement, "branch", Change::set_or_keep(branch));
        Self::set(&mut statement, "base_branch", base_branch);
        Self::set(&mut statement, "worktree_path", worktree_path);
        Self::set(
            &mut statement,
            "agent_mode",
            Change::set_or_keep(agent_mode.map(AgentMode::as_str)),
        );
        let model_provider = model.clone().map(|model| model.provider);
        Self::set(&mut statement, "model_provider", model_provider);
        Self::set(&mut statement, "model_id", model.map(|model| model.model_id));
        Self::set(&mut statement, "effort", effort.map(Effort::as_str));
        Self::set(&mut statement, "fast", Change::set_or_keep(fast));
        Self::set(
            &mut statement,
            "compact_at",
            compact_at.map(|tokens| tokens as i64),
        );
        Self::set(&mut statement, "archived", Change::set_or_keep(archived));
        statement.push(" WHERE id = ").push_bind(id.to_string());
        statement.push(format!(" RETURNING {}", SessionRow::COLUMNS));
        let query = statement.build_query_as::<SessionRow>();
        self.deps.database.get(query).await
    }

    async fn get(&self, id: SessionId) -> StorageResult<Option<Session>> {
        let sql = format!("SELECT {} FROM sessions WHERE id = ?", SessionRow::COLUMNS);
        let query = sqlx::query_as::<_, SessionRow>(AssertSqlSafe(sql)).bind(id.to_string());
        self.deps.database.get(query).await
    }

    async fn list_active(&self) -> StorageResult<Vec<Session>> {
        self.list(false).await
    }

    async fn list_archived(&self) -> StorageResult<Vec<Session>> {
        self.list(true).await
    }

    async fn search(&self, text: &str, limit: usize) -> StorageResult<Vec<Session>> {
        let sql = format!(
            "SELECT {} FROM sessions WHERE id IN (
                SELECT session_id FROM messages
                JOIN sessions ON sessions.id = messages.session_id AND sessions.archived = 0
                    AND sessions.parent_id IS NULL
                WHERE text LIKE ? ESCAPE '\\' GROUP BY session_id ORDER BY MAX(seq) DESC LIMIT ?
             ) ORDER BY created_at, id",
            SessionRow::COLUMNS
        );
        let query = sqlx::query_as::<_, SessionRow>(AssertSqlSafe(sql))
            .bind(Self::containing(text))
            .bind(limit as i64);
        self.deps.database.list(query).await
    }

    async fn delete(&self, id: SessionId) -> StorageResult<()> {
        let statement = sqlx::query("DELETE FROM sessions WHERE id = ?").bind(id.to_string());
        self.deps.database.execute(statement).await
    }
}

#[cfg(test)]
#[path = "sqlite_session_repository_tests.rs"]
mod tests;
