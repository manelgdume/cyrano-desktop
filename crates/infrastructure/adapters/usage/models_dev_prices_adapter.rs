use crate::clients::models_dev::ModelsDevClient;
use async_trait::async_trait;
use cyrano_domain::entities::{ModelPrice, ProviderSpec};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::{FetchModelPrices, ListBundledPrices};
use std::sync::Arc;

/// What [`ModelsDevPricesAdapter`] needs.
pub struct ModelsDevPricesAdapterDeps {
    pub models_dev: Arc<ModelsDevClient>,
}

/// The prices of models.dev: today's, and the ones there were when the app was built.
pub struct ModelsDevPricesAdapter {
    deps: ModelsDevPricesAdapterDeps,
}

impl ModelsDevPricesAdapter {
    /// Written by `cargo test -p cyrano-infrastructure update_bundled_prices -- --ignored`.
    const BUNDLED: &str = include_str!("bundled_prices.json");

    pub fn new(deps: ModelsDevPricesAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl FetchModelPrices for ModelsDevPricesAdapter {
    async fn execute(&self) -> ProviderResult<Vec<ModelPrice>> {
        let listed = self.deps.models_dev.list_providers().await?;
        // It calls the providers of the catalog as the app does.
        let prices: Vec<ModelPrice> = ProviderSpec::catalog()
            .iter()
            .filter_map(|spec| Some((&spec.id, listed.get(&spec.id)?)))
            .flat_map(|(id, provider)| provider.prices(id))
            .collect();
        if prices.is_empty() {
            return Err(ProviderError::request_failed("models.dev: no prices in the list"));
        }
        Ok(prices)
    }
}

impl ListBundledPrices for ModelsDevPricesAdapter {
    fn execute(&self) -> Vec<ModelPrice> {
        // A test checks that it can be read.
        serde_json::from_str(Self::BUNDLED).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "models_dev_prices_adapter_tests.rs"]
mod tests;
