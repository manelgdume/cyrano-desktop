use crate::request::ListModelsUseCaseRequest;
use crate::response::ListModelsUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ListAllModelsService, ListVisibleModelsService};
use cyrano_domain::repositories::CachedModelsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListModelsUseCase`] needs.
pub struct ListModelsUseCaseDeps {
    pub all: Arc<ListAllModelsService>,
    pub visible: Arc<ListVisibleModelsService>,
    pub cached: Arc<dyn CachedModelsRepository>,
}

/// Models for the picker.
pub struct ListModelsUseCase {
    deps: ListModelsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListModelsUseCase {
    pub fn new(deps: ListModelsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: ListModelsUseCaseRequest,
    ) -> Result<ListModelsUseCaseResponse, DomainError> {
        if input.refresh {
            self.deps.cached.delete().await?;
        }
        let models = if input.all {
            self.deps.all.execute().await?.models
        } else {
            self.deps.visible.execute().await?.models
        };
        Ok(ListModelsUseCaseResponse { models })
    }
}

#[cfg(test)]
#[path = "list_models_use_case_tests.rs"]
mod tests;
