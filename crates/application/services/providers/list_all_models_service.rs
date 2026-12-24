use crate::request::{
    BuildProviderConfigServiceRequest, ListProviderSpecsServiceRequest, ReadProviderKeyServiceRequest,
};
use crate::response::ListAllModelsServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{BuildProviderConfigService, ListProviderSpecsService, ReadProviderKeyService};
use cyrano_domain::entities::{CachedModels, ModelInfo, ProviderSpec};
use cyrano_domain::ports::{CurrentTime, ListLlmModels};
use cyrano_domain::repositories::{CachedModelsRepository, SettingsRepository};
use cyrano_domain::request::{GetModelInputsServiceRequest, GetModelOptionsServiceRequest};
use cyrano_domain::services::{GetModelInputsService, GetModelOptionsService};
use cyrano_shared::errors::DomainError;
use futures::future::join_all;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

const MODELS_TTL: Duration = Duration::seconds(120);

/// What [`ListAllModelsService`] needs.
pub struct ListAllModelsServiceDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub specs: Arc<ListProviderSpecsService>,
    pub keys: Arc<ReadProviderKeyService>,
    pub build: Arc<BuildProviderConfigService>,
    pub list_models: Arc<dyn ListLlmModels>,
    pub cached: Arc<dyn CachedModelsRepository>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Every model of every usable provider (hidden ones included). Providers that fail (no
/// server running, bad key) are skipped. Cached for two minutes.
pub struct ListAllModelsService {
    deps: ListAllModelsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListAllModelsService {
    pub fn new(deps: ListAllModelsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListAllModelsServiceResponse, DomainError> {
        let now = self.deps.clock.execute();
        if let Some(models) = self.fresh_cache(now).await? {
            return Ok(ListAllModelsServiceResponse { models });
        }
        let providers = self.usable_providers().await?;
        let models = Self::with_options(self.fetch_models(&providers).await);
        self.deps
            .cached
            .save(&CachedModels {
                fetched_at: now,
                models: models.clone(),
            })
            .await?;
        Ok(ListAllModelsServiceResponse { models })
    }
}

impl ListAllModelsService {
    /// The cached list, while it is younger than [`MODELS_TTL`].
    async fn fresh_cache(&self, now: OffsetDateTime) -> Result<Option<Vec<ModelInfo>>, DomainError> {
        Ok(self
            .deps
            .cached
            .get()
            .await?
            .filter(|cached| now - cached.fetched_at < MODELS_TTL)
            .map(|cached| cached.models))
    }

    /// Providers that need no key, or whose key is in the keychain.
    async fn usable_providers(&self) -> Result<Vec<ProviderSpec>, DomainError> {
        let settings = self.deps.settings.get().await?;
        let mut usable = Vec::new();
        for spec in self
            .deps
            .specs
            .execute(ListProviderSpecsServiceRequest { settings: &settings })
            .specs
        {
            if !spec.needs_key || self.has_key(&spec).await? {
                usable.push(spec);
            }
        }
        Ok(usable)
    }

    async fn has_key(&self, spec: &ProviderSpec) -> Result<bool, DomainError> {
        Ok(self
            .deps
            .keys
            .execute(ReadProviderKeyServiceRequest {
                provider_id: &spec.id,
            })
            .await?
            .key
            .is_some())
    }

    /// Asks every provider at once.
    async fn fetch_models(&self, providers: &[ProviderSpec]) -> Vec<ModelInfo> {
        join_all(providers.iter().map(|spec| self.provider_models(spec)))
            .await
            .into_iter()
            .flatten()
            .collect()
    }

    /// A provider that cannot be reached lists no models instead of failing the whole list.
    async fn provider_models(&self, spec: &ProviderSpec) -> Vec<ModelInfo> {
        match self
            .deps
            .build
            .execute(BuildProviderConfigServiceRequest { spec })
            .await
        {
            Ok(config) => self
                .deps
                .list_models
                .execute(&config.config)
                .await
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        }
    }

    /// Adds what each model accepts (efforts, fast mode, compaction, and the files the provider
    /// said nothing about) from the API docs.
    fn with_options(models: Vec<ModelInfo>) -> Vec<ModelInfo> {
        let options = GetModelOptionsService::new();
        let inputs = GetModelInputsService::new();
        models
            .into_iter()
            .map(|mut model| {
                model.options = options
                    .execute(GetModelOptionsServiceRequest { model: &model.model })
                    .options;
                model.inputs = model.inputs.or_else(|| {
                    let request = GetModelInputsServiceRequest { model: &model.model };
                    Some(inputs.execute(request).inputs)
                });
                model
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "list_all_models_service_tests.rs"]
mod tests;
