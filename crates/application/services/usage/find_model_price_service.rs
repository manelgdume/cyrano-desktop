use crate::request::FindModelPriceServiceRequest;
use crate::response::FindModelPriceServiceResponse;
use cyrano_domain::entities::PriceList;
use cyrano_domain::ports::{CurrentTime, FetchModelPrices, ListBundledPrices};
use cyrano_domain::repositories::PriceListRepository;
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;
use time::OffsetDateTime;

/// What [`FindModelPriceService`] needs.
pub struct FindModelPriceServiceDeps {
    pub list: Arc<dyn PriceListRepository>,
    pub bundled: Arc<dyn ListBundledPrices>,
    pub fetch: Arc<dyn FetchModelPrices>,
    pub clock: Arc<dyn CurrentTime>,
}

/// What a model costs today. Newer prices are looked for once a day, and only when one is needed:
/// who only uses local models never asks for them.
pub struct FindModelPriceService {
    deps: FindModelPriceServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl FindModelPriceService {
    pub fn new(deps: FindModelPriceServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: FindModelPriceServiceRequest<'a>,
    ) -> Result<FindModelPriceServiceResponse, DomainError> {
        let FindModelPriceServiceRequest { model } = request;
        let now = self.deps.clock.execute();
        let list = match self.deps.list.get().await? {
            Some(list) if list.is_fresh(now) => list,
            old => self.refresh(old, now).await?,
        };
        Ok(FindModelPriceServiceResponse {
            price: list.price_of(model).cloned(),
        })
    }
}

impl FindModelPriceService {
    /// Today's list, or the one there was when it cannot be downloaded.
    async fn refresh(&self, old: Option<PriceList>, now: OffsetDateTime) -> Result<PriceList, DomainError> {
        let known = PriceList {
            checked_at: now,
            prices: old.map_or_else(|| self.deps.bundled.execute(), |list| list.prices),
        };
        // Before asking: without a connection it is tried again tomorrow, not on every call.
        self.deps.list.save(&known).await?;
        let prices = match self.deps.fetch.execute().await {
            Ok(prices) => prices,
            failed => {
                failed.or_log("download the prices of the models");
                return Ok(known);
            }
        };
        let list = PriceList {
            checked_at: now,
            prices,
        };
        self.deps.list.save(&list).await?;
        Ok(list)
    }
}

#[cfg(test)]
#[path = "find_model_price_service_tests.rs"]
mod tests;
