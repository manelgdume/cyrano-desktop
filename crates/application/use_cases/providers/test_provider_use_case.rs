use crate::request::{ResolveProviderConfigServiceRequest, TestProviderUseCaseRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveProviderConfigService;
use cyrano_domain::ports::TestLlmProvider;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`TestProviderUseCase`] needs.
pub struct TestProviderUseCaseDeps {
    pub config: Arc<ResolveProviderConfigService>,
    pub test: Arc<dyn TestLlmProvider>,
}

/// "Test": one cheap authenticated call.
pub struct TestProviderUseCase {
    deps: TestProviderUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl TestProviderUseCase {
    pub fn new(deps: TestProviderUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: TestProviderUseCaseRequest<'a>) -> Result<(), DomainError> {
        let TestProviderUseCaseRequest { provider_id } = request;
        let config = self
            .deps
            .config
            .execute(ResolveProviderConfigServiceRequest { provider_id })
            .await?;
        self.deps
            .test
            .execute(&config.config)
            .await
            .map_err(DomainError::from)
    }
}

#[cfg(test)]
#[path = "test_provider_use_case_tests.rs"]
mod tests;
