use super::project_row::ProjectRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{Project, ProjectId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::ProjectRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqliteProjectRepository`] needs.
pub struct SqliteProjectRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// Projects. What is stored for one goes with it (`ON DELETE CASCADE`).
pub struct SqliteProjectRepository {
    deps: SqliteProjectRepositoryDeps,
}

impl SqliteProjectRepository {
    pub fn new(deps: SqliteProjectRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ProjectRepository for SqliteProjectRepository {
    async fn save(&self, project: &Project) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO projects (id, name, root_path, created_at) VALUES (?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, root_path = excluded.root_path",
        )
        .bind(project.id.to_string())
        .bind(&project.name)
        .bind(&project.root_path)
        .bind(SqliteValue::from_time(project.created_at));
        self.deps.database.execute(statement).await
    }

    async fn get(&self, id: ProjectId) -> StorageResult<Option<Project>> {
        let sql = format!("SELECT {} FROM projects WHERE id = ?", ProjectRow::COLUMNS);
        let query = sqlx::query_as::<_, ProjectRow>(AssertSqlSafe(sql)).bind(id.to_string());
        self.deps.database.get(query).await
    }

    async fn get_by_path(&self, root_path: &str) -> StorageResult<Option<Project>> {
        let sql = format!("SELECT {} FROM projects WHERE root_path = ?", ProjectRow::COLUMNS);
        let query = sqlx::query_as::<_, ProjectRow>(AssertSqlSafe(sql)).bind(root_path);
        self.deps.database.get(query).await
    }

    async fn list(&self) -> StorageResult<Vec<Project>> {
        let sql = format!(
            "SELECT {} FROM projects ORDER BY created_at, id",
            ProjectRow::COLUMNS
        );
        self.deps
            .database
            .list(sqlx::query_as::<_, ProjectRow>(AssertSqlSafe(sql)))
            .await
    }

    async fn delete(&self, id: ProjectId) -> StorageResult<()> {
        let statement = sqlx::query("DELETE FROM projects WHERE id = ?").bind(id.to_string());
        self.deps.database.execute(statement).await
    }
}

#[cfg(test)]
#[path = "sqlite_project_repository_tests.rs"]
mod tests;
