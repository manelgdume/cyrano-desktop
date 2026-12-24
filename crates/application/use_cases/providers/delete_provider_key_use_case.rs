use crate::request::{ClearProviderKeyServiceRequest, DeleteProviderKeyUseCaseRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::ClearProviderKeyService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`DeleteProviderKeyUseCase`] needs.
pub struct DeleteProviderKeyUseCaseDeps {
    pub delete: Arc<ClearProviderKeyService>,
}

pub struct DeleteProviderKeyUseCase {
    deps: DeleteProviderKeyUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl DeleteProviderKeyUseCase {
    pub fn new(deps: DeleteProviderKeyUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: DeleteProviderKeyUseCaseRequest<'a>) -> Result<(), DomainError> {
        let DeleteProviderKeyUseCaseRequest { provider_id } = request;
        self.deps
            .delete
            .execute(ClearProviderKeyServiceRequest { provider_id })
            .await
    }
}

#[cfg(test)]
#[path = "delete_provider_key_use_case_tests.rs"]
mod tests;
