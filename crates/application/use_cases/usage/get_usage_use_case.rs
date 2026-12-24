use crate::request::{GetUsageUseCaseRequest, ListProviderSpecsServiceRequest};
use crate::response::{GetUsageUseCaseResponse, ProviderUsage};
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListProviderSpecsService;
use cyrano_domain::entities::{ModelUsage, ProviderSpec};
use cyrano_domain::ports::CurrentTime;
use cyrano_domain::repositories::{SettingsRepository, UsageRepository};
use cyrano_shared::errors::DomainError;
use std::cmp::Reverse;
use std::sync::Arc;

/// What [`GetUsageUseCase`] needs.
pub struct GetUsageUseCaseDeps {
    pub ledger: Arc<dyn UsageRepository>,
    pub settings: Arc<dyn SettingsRepository>,
    pub specs: Arc<ListProviderSpecsService>,
    pub clock: Arc<dyn CurrentTime>,
}

pub struct GetUsageUseCase {
    deps: GetUsageUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetUsageUseCase {
    pub fn new(deps: GetUsageUseCaseDeps) -> Self {
        Self { deps }
    }

    /// What was spent in a period, by provider and by session.
    pub async fn execute(
        &self,
        request: GetUsageUseCaseRequest,
    ) -> Result<GetUsageUseCaseResponse, DomainError> {
        let GetUsageUseCaseRequest { period } = request;
        let since = period.since(self.deps.clock.execute());
        let models = self.deps.ledger.sum_by_model(since).await?;
        let sessions = self.deps.ledger.sum_by_session(since).await?;
        let settings = self.deps.settings.get().await?;
        let specs = self
            .deps
            .specs
            .execute(ListProviderSpecsServiceRequest { settings: &settings })
            .specs;
        Ok(GetUsageUseCaseResponse {
            total: models.iter().map(|usage| usage.total).sum(),
            providers: Self::by_provider(models, &specs),
            sessions,
        })
    }
}

impl GetUsageUseCase {
    fn by_provider(models: Vec<ModelUsage>, specs: &[ProviderSpec]) -> Vec<ProviderUsage> {
        let mut providers: Vec<ProviderUsage> = Vec::new();
        for usage in models {
            let id = &usage.model.provider;
            if let Some(provider) = providers.iter_mut().find(|provider| provider.id == *id) {
                provider.total = provider.total + usage.total;
                provider.models.push(usage);
                continue;
            }
            providers.push(ProviderUsage {
                id: id.clone(),
                label: specs
                    .iter()
                    .find(|spec| spec.id == *id)
                    .map_or_else(|| id.clone(), |spec| spec.label.clone()),
                total: usage.total,
                models: vec![usage],
            });
        }
        // What costs nothing goes by its tokens.
        providers
            .sort_by_key(|provider| Reverse((provider.total.cost, provider.total.usage.context_tokens())));
        providers
    }
}

#[cfg(test)]
#[path = "get_usage_use_case_tests.rs"]
mod tests;
