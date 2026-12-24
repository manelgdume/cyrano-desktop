//! A row of the `messages` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::{Message, MessageId, SessionId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::value_objects::{ModelRef, Role};
use sqlx::query::Query;
use sqlx::sqlite::SqliteArguments;
use sqlx::{FromRow, Sqlite};

#[derive(FromRow)]
pub(in crate::repositories) struct MessageRow {
    id: String,
    session_id: String,
    role: String,
    blocks: String,
    model: Option<String>,
    usage: Option<String>,
    provider_state: Option<String>,
    created_at: i64,
}

impl MessageRow {
    pub(super) const COLUMNS: &str = "id, session_id, role, blocks, model, usage, provider_state, created_at";

    /// The statement that adds a message at the end of its session.
    pub(in crate::repositories) fn insert(
        message: &Message,
    ) -> StorageResult<Query<'static, Sqlite, SqliteArguments>> {
        Ok(sqlx::query(
            "INSERT INTO messages (id, session_id, role, blocks, text, model, usage, provider_state, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(message.id.to_string())
        .bind(message.session_id.to_string())
        .bind(message.role.as_str())
        .bind(SqliteValue::from_parts(&message.blocks)?)
        .bind(message.text())
        .bind(message.model.as_ref().map(ModelRef::key))
        .bind(message.usage.as_ref().map(SqliteValue::from_parts).transpose()?)
        .bind(message.provider_state.as_ref().map(SqliteValue::from_parts).transpose()?)
        .bind(SqliteValue::from_time(message.created_at)))
    }
}

impl TryFrom<MessageRow> for Message {
    type Error = StorageError;

    fn try_from(row: MessageRow) -> StorageResult<Self> {
        Ok(Self {
            id: MessageId(SqliteValue::to_id(&row.id)?),
            session_id: SessionId(SqliteValue::to_id(&row.session_id)?),
            role: SqliteValue::to_named("role", &row.role, Role::parse)?,
            blocks: SqliteValue::to_parts(&row.blocks)?,
            model: row.model.and_then(|key| ModelRef::parse(&key).ok()),
            usage: row.usage.as_deref().map(SqliteValue::to_parts).transpose()?,
            provider_state: row
                .provider_state
                .as_deref()
                .map(SqliteValue::to_parts)
                .transpose()?,
            created_at: SqliteValue::to_time(row.created_at)?,
        })
    }
}
