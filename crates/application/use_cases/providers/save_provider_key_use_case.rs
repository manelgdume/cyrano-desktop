use crate::request::{SaveProviderKeyUseCaseRequest, StoreProviderKeyServiceRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::StoreProviderKeyService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`SaveProviderKeyUseCase`] needs.
pub struct SaveProviderKeyUseCaseDeps {
    pub store: Arc<StoreProviderKeyService>,
}

/// "Save": stores the key in the OS keychain.
pub struct SaveProviderKeyUseCase {
    deps: SaveProviderKeyUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SaveProviderKeyUseCase {
    pub fn new(deps: SaveProviderKeyUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, input: SaveProviderKeyUseCaseRequest) -> Result<(), DomainError> {
        self.deps
            .store
            .execute(StoreProviderKeyServiceRequest {
                provider_id: &input.provider_id,
                key: &input.key,
            })
            .await
    }
}

#[cfg(test)]
#[path = "save_provider_key_use_case_tests.rs"]
mod tests;
