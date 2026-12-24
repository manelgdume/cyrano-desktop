use super::price_list_row::PriceListRow;
use crate::clients::sqlite::{SqliteClient, SqliteValue};
use async_trait::async_trait;
use cyrano_domain::entities::PriceList;
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::PriceListRepository;
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// What [`SqlitePriceListRepository`] needs.
pub struct SqlitePriceListRepositoryDeps {
    pub database: Arc<SqliteClient>,
}

/// The last list of prices, in the only row of its table.
pub struct SqlitePriceListRepository {
    deps: SqlitePriceListRepositoryDeps,
}

impl SqlitePriceListRepository {
    pub fn new(deps: SqlitePriceListRepositoryDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl PriceListRepository for SqlitePriceListRepository {
    async fn save(&self, list: &PriceList) -> StorageResult<()> {
        let statement = sqlx::query(
            "INSERT INTO price_list (id, checked_at, prices) VALUES (1, ?, ?)
             ON CONFLICT(id) DO UPDATE SET checked_at = excluded.checked_at, prices = excluded.prices",
        )
        .bind(SqliteValue::from_time(list.checked_at))
        .bind(SqliteValue::from_parts(&list.prices)?);
        self.deps.database.execute(statement).await
    }

    async fn get(&self) -> StorageResult<Option<PriceList>> {
        let sql = format!("SELECT {} FROM price_list", PriceListRow::COLUMNS);
        let query = sqlx::query_as::<_, PriceListRow>(AssertSqlSafe(sql));
        self.deps.database.get(query).await
    }
}

#[cfg(test)]
#[path = "sqlite_price_list_repository_tests.rs"]
mod tests;
