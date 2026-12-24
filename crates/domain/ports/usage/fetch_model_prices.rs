use crate::entities::ModelPrice;
use crate::exceptions::ProviderResult;
use async_trait::async_trait;

/// Downloads what the models of the catalog cost today.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait FetchModelPrices: Send + Sync {
    async fn execute(&self) -> ProviderResult<Vec<ModelPrice>>;
}
