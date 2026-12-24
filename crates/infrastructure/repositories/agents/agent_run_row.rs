//! A row of the `agent_runs` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{AgentRun, AgentRunId, MessageId, SessionId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::value_objects::{AgentRunEnd, AgentRunState};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct AgentRunRow {
    id: String,
    session_id: String,
    prompt_id: String,
    state: String,
    detail: Option<String>,
    context_tokens: i64,
    created_at: i64,
    started_at: Option<i64>,
    updated_at: i64,
}

impl AgentRunRow {
    pub(super) const COLUMNS: &str =
        "id, session_id, prompt_id, state, detail, context_tokens, created_at, started_at, updated_at";

    /// Name of a state in the `state` column.
    pub(super) fn state_name(state: &AgentRunState) -> &'static str {
        match state {
            AgentRunState::Queued => "queued",
            AgentRunState::Running => "running",
            AgentRunState::NeedsPermission => "needs_permission",
            AgentRunState::Ended(end) => match end {
                AgentRunEnd::Replied => "replied",
                AgentRunEnd::ReadyForReview => "ready_for_review",
                AgentRunEnd::PlanPresented => "plan_presented",
                AgentRunEnd::StepLimit => "step_limit",
                AgentRunEnd::OutputLimit => "output_limit",
                AgentRunEnd::Declined { .. } => "declined",
                AgentRunEnd::Stopped => "stopped",
                AgentRunEnd::Interrupted => "interrupted",
                AgentRunEnd::Failed { .. } => "failed",
            },
        }
    }

    /// What the `detail` column says of a state.
    pub(super) fn detail(state: &AgentRunState) -> Option<&str> {
        match state {
            AgentRunState::Ended(AgentRunEnd::Declined { reason }) => reason.as_deref(),
            AgentRunState::Ended(AgentRunEnd::Failed { message }) => Some(message),
            _ => None,
        }
    }

    fn state(name: &str, detail: Option<String>) -> Option<AgentRunState> {
        let end = match name {
            "queued" => return Some(AgentRunState::Queued),
            "running" => return Some(AgentRunState::Running),
            "needs_permission" => return Some(AgentRunState::NeedsPermission),
            "replied" => AgentRunEnd::Replied,
            "ready_for_review" => AgentRunEnd::ReadyForReview,
            "plan_presented" => AgentRunEnd::PlanPresented,
            "step_limit" => AgentRunEnd::StepLimit,
            "output_limit" => AgentRunEnd::OutputLimit,
            "declined" => AgentRunEnd::Declined { reason: detail },
            "stopped" => AgentRunEnd::Stopped,
            "interrupted" => AgentRunEnd::Interrupted,
            "failed" => AgentRunEnd::Failed {
                message: detail.unwrap_or_default(),
            },
            _ => return None,
        };
        Some(AgentRunState::Ended(end))
    }
}

impl TryFrom<AgentRunRow> for AgentRun {
    type Error = StorageError;

    fn try_from(row: AgentRunRow) -> StorageResult<Self> {
        let state = AgentRunRow::state(&row.state, row.detail)
            .ok_or_else(|| StorageError::unavailable(format!("unknown run state `{}`", row.state)))?;
        Ok(Self {
            id: AgentRunId(SqliteValue::to_id(&row.id)?),
            session_id: SessionId(SqliteValue::to_id(&row.session_id)?),
            prompt_id: MessageId(SqliteValue::to_id(&row.prompt_id)?),
            state,
            context_tokens: row.context_tokens.max(0) as u64,
            created_at: SqliteValue::to_time(row.created_at)?,
            started_at: row.started_at.map(SqliteValue::to_time).transpose()?,
            updated_at: SqliteValue::to_time(row.updated_at)?,
        })
    }
}
