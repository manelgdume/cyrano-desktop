//! A row of the `tool_calls` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{AgentRunId, SessionId, ToolCall, ToolCallId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::value_objects::{ToolCallStatus, ToolKind};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct ToolCallRow {
    id: String,
    session_id: String,
    run_id: String,
    tool_use_id: String,
    name: String,
    kind: String,
    input: String,
    output: Option<String>,
    status: String,
    meta: String,
    started_at: i64,
    finished_at: Option<i64>,
}

impl ToolCallRow {
    pub(super) const COLUMNS: &str =
        "id, session_id, run_id, tool_use_id, name, kind, input, output, status, meta, started_at, finished_at";
}

impl TryFrom<ToolCallRow> for ToolCall {
    type Error = StorageError;

    fn try_from(row: ToolCallRow) -> StorageResult<Self> {
        Ok(Self {
            id: ToolCallId(SqliteValue::to_id(&row.id)?),
            session_id: SessionId(SqliteValue::to_id(&row.session_id)?),
            run_id: AgentRunId(SqliteValue::to_id(&row.run_id)?),
            tool_use_id: row.tool_use_id,
            name: row.name,
            kind: SqliteValue::to_named("tool kind", &row.kind, ToolKind::parse)?,
            input: SqliteValue::to_parts(&row.input)?,
            output: row.output,
            status: SqliteValue::to_named("tool status", &row.status, ToolCallStatus::parse)?,
            meta: SqliteValue::to_parts(&row.meta)?,
            started_at: SqliteValue::to_time(row.started_at)?,
            finished_at: row.finished_at.map(SqliteValue::to_time).transpose()?,
        })
    }
}
