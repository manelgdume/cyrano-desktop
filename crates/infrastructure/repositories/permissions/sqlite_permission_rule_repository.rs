use super::permission_rule_row::PermissionRuleRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::{PermissionRule, PermissionRuleId};
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::PermissionRuleRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqlitePermissionRuleRepository`] needs.
pub struct SqlitePermissionRuleRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// The "always allow" rules.
pub struct SqlitePermissionRuleRepository {
    deps: SqlitePermissionRuleRepositoryDeps,
}

impl SqlitePermissionRuleRepository {
    pub fn new(deps: SqlitePermissionRuleRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl PermissionRuleRepository for SqlitePermissionRuleRepository {
    async fn create(&self, rule: &PermissionRule) -> StorageResult<()> {
        let statement =
            sqlx::query("INSERT INTO permission_rules (id, tool, pattern, created_at) VALUES (?, ?, ?, ?)")
                .bind(rule.id.to_string())
                .bind(&rule.tool)
                .bind(&rule.pattern)
                .bind(SqliteValue::from_time(rule.created_at));
        self.deps.database.execute(statement).await
    }

    async fn list(&self) -> StorageResult<Vec<PermissionRule>> {
        let sql = format!(
            "SELECT {} FROM permission_rules ORDER BY created_at",
            PermissionRuleRow::COLUMNS
        );
        self.deps
            .database
            .list(sqlx::query_as::<_, PermissionRuleRow>(AssertSqlSafe(sql)))
            .await
    }

    async fn delete(&self, id: PermissionRuleId) -> StorageResult<()> {
        let statement = sqlx::query("DELETE FROM permission_rules WHERE id = ?").bind(id.to_string());
        self.deps.database.execute(statement).await
    }
}

#[cfg(test)]
#[path = "sqlite_permission_rule_repository_tests.rs"]
mod tests;
