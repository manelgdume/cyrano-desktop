//! The app's SQLite database (sqlx): one pool for the whole app, WAL journal, foreign keys on.

use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::query::{Query, QueryAs};
use sqlx::sqlite::{
    SqliteArguments, SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteRow, SqliteSynchronous,
};
use sqlx::{FromRow, Sqlite, SqlitePool};
use std::path::Path;

/// Runs the statements of the repositories. Every failure is a [`StorageError`].
pub struct SqliteClient {
    pool: SqlitePool,
}

impl SqliteClient {
    /// Opens (creating if needed) the database file with the schema of `migrations/`.
    pub async fn open(path: &Path) -> StorageResult<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal);
        Self::connect(options, 8).await
    }

    /// In-memory database with the same schema, for tests.
    pub async fn open_in_memory() -> StorageResult<Self> {
        // One connection: every connection to `:memory:` is a different database.
        Self::connect(SqliteConnectOptions::new().in_memory(true), 1).await
    }

    async fn connect(options: SqliteConnectOptions, max_connections: u32) -> StorageResult<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(max_connections)
            .connect_with(options.foreign_keys(true))
            .await
            .map_err(StorageError::unavailable)?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(StorageError::unavailable)?;
        Ok(Self { pool })
    }

    /// Runs an insert, an update or a delete.
    pub(crate) async fn execute<'q>(
        &self,
        statement: Query<'q, Sqlite, SqliteArguments>,
    ) -> StorageResult<()> {
        statement.execute(&self.pool).await.map_err(Self::failure)?;
        Ok(())
    }

    /// Runs several statements in a transaction: all of them, or none if one fails.
    pub(crate) async fn execute_together<'q>(
        &self,
        statements: impl IntoIterator<Item = Query<'q, Sqlite, SqliteArguments>> + Send,
    ) -> StorageResult<()> {
        let statements: Vec<_> = statements.into_iter().collect();
        let mut transaction = self.pool.begin().await.map_err(Self::failure)?;
        for statement in statements {
            statement
                .execute(&mut *transaction)
                .await
                .map_err(Self::failure)?;
        }
        transaction.commit().await.map_err(Self::failure)
    }

    /// The only row a query finds, if any, as an entity.
    pub(crate) async fn get<'q, Row, Entity>(
        &self,
        query: QueryAs<'q, Sqlite, Row, SqliteArguments>,
    ) -> StorageResult<Option<Entity>>
    where
        Row: for<'r> FromRow<'r, SqliteRow> + Send + Unpin,
        Entity: TryFrom<Row, Error = StorageError>,
    {
        let row = query
            .fetch_optional(&self.pool)
            .await
            .map_err(StorageError::unavailable)?;
        row.map(Entity::try_from).transpose()
    }

    /// Every row a query finds, as entities.
    pub(crate) async fn list<'q, Row, Entity>(
        &self,
        query: QueryAs<'q, Sqlite, Row, SqliteArguments>,
    ) -> StorageResult<Vec<Entity>>
    where
        Row: for<'r> FromRow<'r, SqliteRow> + Send + Unpin,
        Entity: TryFrom<Row, Error = StorageError>,
    {
        let rows = query
            .fetch_all(&self.pool)
            .await
            .map_err(StorageError::unavailable)?;
        rows.into_iter().map(Entity::try_from).collect()
    }

    fn failure(error: sqlx::Error) -> StorageError {
        match &error {
            sqlx::Error::Database(refused) if refused.is_unique_violation() => {
                StorageError::Conflict(refused.message().to_string())
            }
            _ => StorageError::unavailable(error),
        }
    }
}

#[cfg(test)]
#[path = "sqlite_client_tests.rs"]
mod tests;
