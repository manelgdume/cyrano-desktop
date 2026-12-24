use crate::entities::PriceList;
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The last list of prices.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PriceListRepository: Send + Sync {
    async fn save(&self, list: &PriceList) -> StorageResult<()>;
    /// `None` until the first one is saved.
    async fn get(&self) -> StorageResult<Option<PriceList>>;
}
