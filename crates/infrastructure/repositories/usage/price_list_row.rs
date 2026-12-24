//! A row of the `price_list` table.

use crate::clients::sqlite::SqliteValue;
use cyrano_domain::entities::PriceList;
use cyrano_domain::exceptions::{StorageError, StorageResult};
use sqlx::FromRow;

#[derive(FromRow)]
pub(super) struct PriceListRow {
    checked_at: i64,
    prices: String,
}

impl PriceListRow {
    pub(super) const COLUMNS: &str = "checked_at, prices";
}

impl TryFrom<PriceListRow> for PriceList {
    type Error = StorageError;

    fn try_from(row: PriceListRow) -> StorageResult<Self> {
        Ok(Self {
            checked_at: SqliteValue::to_time(row.checked_at)?,
            prices: SqliteValue::to_parts(&row.prices)?,
        })
    }
}
