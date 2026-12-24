use crate::request::ReadProviderKeyServiceRequest;
use crate::response::ReadProviderKeyServiceResponse;
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::repositories::SecretRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ReadProviderKeyService`] needs.
pub struct ReadProviderKeyServiceDeps {
    pub secrets: Arc<dyn SecretRepository>,
}

/// The API key saved for a provider, if any.
pub struct ReadProviderKeyService {
    deps: ReadProviderKeyServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ReadProviderKeyService {
    pub fn new(deps: ReadProviderKeyServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ReadProviderKeyServiceRequest<'a>,
    ) -> Result<ReadProviderKeyServiceResponse, DomainError> {
        let ReadProviderKeyServiceRequest { provider_id } = request;
        let key = self
            .deps
            .secrets
            .get(&ProviderSpec::secret_key(provider_id))
            .await?;
        Ok(ReadProviderKeyServiceResponse { key })
    }
}

#[cfg(test)]
#[path = "read_provider_key_service_tests.rs"]
mod tests;
