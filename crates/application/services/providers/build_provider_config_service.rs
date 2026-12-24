use crate::request::{BuildProviderConfigServiceRequest, ReadProviderKeyServiceRequest};
use crate::response::BuildProviderConfigServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ReadProviderKeyService;
use cyrano_domain::entities::ProviderConfig;
use cyrano_domain::exceptions::ProviderError;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`BuildProviderConfigService`] needs.
pub struct BuildProviderConfigServiceDeps {
    pub keys: Arc<ReadProviderKeyService>,
}

/// How to reach a known provider, with its key. Fails when the provider needs a key and has
/// none.
pub struct BuildProviderConfigService {
    deps: BuildProviderConfigServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl BuildProviderConfigService {
    pub fn new(deps: BuildProviderConfigServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: BuildProviderConfigServiceRequest<'a>,
    ) -> Result<BuildProviderConfigServiceResponse, DomainError> {
        let BuildProviderConfigServiceRequest { spec } = request;
        let api_key = self
            .deps
            .keys
            .execute(ReadProviderKeyServiceRequest {
                provider_id: &spec.id,
            })
            .await?;
        if spec.needs_key && api_key.key.is_none() {
            return Err(ProviderError::MissingKey(spec.label.clone()).into());
        }
        Ok(BuildProviderConfigServiceResponse {
            config: ProviderConfig {
                id: spec.id.clone(),
                label: spec.label.clone(),
                kind: spec.kind,
                family: spec.family,
                base_url: spec.base_url.clone(),
                api_key: api_key.key,
                local: spec.local,
            },
        })
    }
}

#[cfg(test)]
#[path = "build_provider_config_service_tests.rs"]
mod tests;
