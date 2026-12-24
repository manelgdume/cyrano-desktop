use crate::request::{FindModelPriceServiceRequest, RecordUsageServiceRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::FindModelPriceService;
use cyrano_domain::entities::{BilledCall, ProviderConfig, UsageEntry, UsageEntryId};
use cyrano_domain::ports::{CurrentTime, GenerateId};
use cyrano_domain::repositories::UsageRepository;
use cyrano_domain::value_objects::{ModelRef, RequestUsage, Usage, UsageCharge};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`RecordUsageService`] needs.
pub struct RecordUsageServiceDeps {
    pub ledger: Arc<dyn UsageRepository>,
    pub find_price: Arc<FindModelPriceService>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Writes in the usage ledger what a request to a model cost: what the provider says or, if it
/// says nothing, its tokens at the price of the day.
pub struct RecordUsageService {
    deps: RecordUsageServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl RecordUsageService {
    pub fn new(deps: RecordUsageServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: RecordUsageServiceRequest<'a>) -> Result<(), DomainError> {
        let RecordUsageServiceRequest {
            session_id,
            config,
            model,
            usage,
        } = request;
        let entry = |model: ModelRef, usage: Usage, charge: UsageCharge| UsageEntry {
            id: UsageEntryId(self.deps.ids.execute()),
            created_at: self.deps.clock.execute(),
            session_id,
            model,
            usage,
            charge,
        };
        let calls = match usage {
            RequestUsage::Measured(calls) => calls,
            RequestUsage::Unmeasured => {
                let entry = entry(model.clone(), Usage::default(), Self::unknown_charge(config));
                return Ok(self.deps.ledger.create(&entry).await?);
            }
        };
        for call in calls {
            let served = Self::served_model(model, call.served_by.as_deref());
            let charge = self.charge(config, &served, &call).await?;
            self.deps
                .ledger
                .create(&entry(served, call.usage, charge))
                .await?;
        }
        Ok(())
    }
}

impl RecordUsageService {
    async fn charge(
        &self,
        config: &ProviderConfig,
        model: &ModelRef,
        call: &BilledCall,
    ) -> Result<UsageCharge, DomainError> {
        if let Some(cost) = call.reported_cost {
            return Ok(UsageCharge::Priced(cost));
        }
        // Some servers do not say what they used.
        if config.is_free() || call.usage == Usage::default() {
            return Ok(Self::unknown_charge(config));
        }
        // Nobody lists what the user's own endpoints cost.
        if config.local {
            return Ok(UsageCharge::Unpriced);
        }
        let price = self
            .deps
            .find_price
            .execute(FindModelPriceServiceRequest { model })
            .await?
            .price;
        Ok(price
            .and_then(|price| price.cost_of(&call.usage, call.fast))
            .map_or(UsageCharge::Unpriced, UsageCharge::Priced))
    }

    /// What is said of a call whose tokens are not known.
    fn unknown_charge(config: &ProviderConfig) -> UsageCharge {
        if config.is_free() {
            UsageCharge::Free
        } else {
            UsageCharge::Unmeasured
        }
    }

    /// The model that answered. A dated version of the one asked for (`gpt-5.5-2026-04-23`) is
    /// that same one: the lists of prices do not have them all.
    fn served_model(asked: &ModelRef, served_by: Option<&str>) -> ModelRef {
        let Some(served_by) = served_by.filter(|served_by| !served_by.is_empty()) else {
            return asked.clone();
        };
        let is_dated = served_by.strip_prefix(&asked.model_id).is_some_and(|rest| {
            let digits = rest.chars().filter(char::is_ascii_digit).count();
            digits == 8
                && rest
                    .chars()
                    .all(|letter| letter == '-' || letter.is_ascii_digit())
        });
        if is_dated {
            asked.clone()
        } else {
            ModelRef::new(&asked.provider, served_by)
        }
    }
}

#[cfg(test)]
#[path = "record_usage_service_tests.rs"]
mod tests;
