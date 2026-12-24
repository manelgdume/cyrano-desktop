//! Rows that add up the `usage_entries` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{ModelUsage, SessionId, SessionUsage, UsageTotal, UsedSession};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::value_objects::{Cost, ModelRef, Usage};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct UsageTotalRow {
    cost: i64,
    input_tokens: i64,
    output_tokens: i64,
    cache_read_tokens: i64,
    cache_write_tokens: i64,
    calls: i64,
    free_calls: i64,
    unpriced_calls: i64,
    unmeasured_calls: i64,
}

impl UsageTotalRow {
    pub(super) const COLUMNS: &str = "
        COALESCE(SUM(cost), 0) AS cost,
        SUM(input_tokens) AS input_tokens,
        SUM(output_tokens) AS output_tokens,
        SUM(cache_read_tokens) AS cache_read_tokens,
        SUM(cache_write_tokens) AS cache_write_tokens,
        COUNT(*) AS calls,
        SUM(charge = 'free') AS free_calls,
        SUM(charge = 'unpriced') AS unpriced_calls,
        SUM(charge = 'unmeasured') AS unmeasured_calls";
    /// What costs nothing goes by its tokens.
    pub(super) const MOST_EXPENSIVE_FIRST: &str = "
        SUM(cost) DESC NULLS LAST,
        SUM(input_tokens + output_tokens + cache_read_tokens + cache_write_tokens) DESC";
}

impl From<UsageTotalRow> for UsageTotal {
    fn from(row: UsageTotalRow) -> Self {
        Self {
            cost: Cost::from_picodollars(row.cost as u64),
            usage: Usage {
                input_tokens: row.input_tokens as u64,
                output_tokens: row.output_tokens as u64,
                cache_read_tokens: row.cache_read_tokens as u64,
                cache_write_tokens: row.cache_write_tokens as u64,
            },
            calls: row.calls as u64,
            free_calls: row.free_calls as u64,
            unpriced_calls: row.unpriced_calls as u64,
            unmeasured_calls: row.unmeasured_calls as u64,
        }
    }
}

#[derive(FromRow)]
pub(super) struct ModelUsageRow {
    provider: String,
    model_id: String,
    #[sqlx(flatten)]
    total: UsageTotalRow,
}

impl TryFrom<ModelUsageRow> for ModelUsage {
    type Error = StorageError;

    fn try_from(row: ModelUsageRow) -> StorageResult<Self> {
        Ok(Self {
            model: ModelRef::new(row.provider, row.model_id),
            total: row.total.into(),
        })
    }
}

/// The session and its project are null for the deleted ones.
#[derive(FromRow)]
pub(super) struct SessionUsageRow {
    id: Option<String>,
    title: Option<String>,
    project: Option<String>,
    #[sqlx(flatten)]
    total: UsageTotalRow,
}

impl TryFrom<SessionUsageRow> for SessionUsage {
    type Error = StorageError;

    fn try_from(row: SessionUsageRow) -> StorageResult<Self> {
        let session = match (row.id, row.title, row.project) {
            (Some(id), Some(title), Some(project)) => Some(UsedSession {
                id: SessionId(SqliteValue::to_id(&id)?),
                title,
                project,
            }),
            _ => None,
        };
        Ok(Self {
            session,
            total: row.total.into(),
        })
    }
}
