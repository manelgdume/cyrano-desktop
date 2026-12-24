//! A row of the `sessions` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{ProjectId, Session, SessionId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::value_objects::{AgentMode, Effort, ModelRef};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct SessionRow {
    id: String,
    project_id: String,
    parent_id: Option<String>,
    title: String,
    branch: Option<String>,
    base_branch: Option<String>,
    worktree_path: Option<String>,
    agent_mode: String,
    model_provider: Option<String>,
    model_id: Option<String>,
    effort: Option<String>,
    fast: bool,
    compact_at: Option<i64>,
    archived: bool,
    created_at: i64,
    updated_at: i64,
}

impl SessionRow {
    pub(super) const COLUMNS: &str =
        "id, project_id, parent_id, title, branch, base_branch, worktree_path, agent_mode, \
         model_provider, model_id, effort, fast, compact_at, archived, created_at, updated_at";
}

impl TryFrom<SessionRow> for Session {
    type Error = StorageError;

    fn try_from(row: SessionRow) -> StorageResult<Self> {
        Ok(Self {
            id: SessionId(SqliteValue::to_id(&row.id)?),
            project_id: ProjectId(SqliteValue::to_id(&row.project_id)?),
            parent_id: row
                .parent_id
                .map(|id| SqliteValue::to_id(&id).map(SessionId))
                .transpose()?,
            title: row.title,
            branch: row.branch,
            base_branch: row.base_branch,
            worktree_path: row.worktree_path,
            agent_mode: SqliteValue::to_named("agent mode", &row.agent_mode, AgentMode::parse)?,
            model: row
                .model_provider
                .zip(row.model_id)
                .map(|(provider, model_id)| ModelRef::new(provider, model_id)),
            effort: row.effort.as_deref().and_then(Effort::parse),
            fast: row.fast,
            compact_at: row.compact_at.map(|tokens| tokens.max(0) as u64),
            archived: row.archived,
            created_at: SqliteValue::to_time(row.created_at)?,
            updated_at: SqliteValue::to_time(row.updated_at)?,
        })
    }
}
