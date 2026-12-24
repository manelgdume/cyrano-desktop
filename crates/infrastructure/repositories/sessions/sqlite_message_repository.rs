use super::message_row::MessageRow;
use crate::clients::sqlite::SqliteClient;
use async_trait::async_trait;
use cyrano_domain::entities::{Message, MessageId, SessionId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::MessageRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqliteMessageRepository`] needs.
pub struct SqliteMessageRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Messages, in the order they were added.
pub struct SqliteMessageRepository {
    deps: SqliteMessageRepositoryDeps,
}

impl SqliteMessageRepository {
    pub fn new(deps: SqliteMessageRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl MessageRepository for SqliteMessageRepository {
    async fn create(&self, message: &Message) -> StorageResult<()> {
        self.deps.database.execute(MessageRow::insert(message)?).await
    }

    async fn list_by_session(&self, session_id: SessionId) -> StorageResult<Vec<Message>> {
        let sql = format!(
            "SELECT {} FROM messages WHERE session_id = ? ORDER BY seq",
            MessageRow::COLUMNS
        );
        let query = sqlx::query_as::<_, MessageRow>(AssertSqlSafe(sql)).bind(session_id.to_string());
        self.deps.database.list(query).await
    }

    async fn delete_from(&self, session_id: SessionId, id: MessageId) -> StorageResult<()> {
        let statement = sqlx::query(
            "DELETE FROM messages WHERE session_id = ?1
               AND seq >= (SELECT seq FROM messages WHERE id = ?2 AND session_id = ?1)",
        )
        .bind(session_id.to_string())
        .bind(id.to_string());
        self.deps.database.execute(statement).await
    }
}

#[cfg(test)]
#[path = "sqlite_message_repository_tests.rs"]
mod tests;
