use crate::response::ListVisibleModelsServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListAllModelsService;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_domain::request::FilterVisibleModelsServiceRequest;
use cyrano_domain::services::FilterVisibleModelsService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListVisibleModelsService`] needs.
pub struct ListVisibleModelsServiceDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub all: Arc<ListAllModelsService>,
}

/// Models for the picker: the ones the user did not hide.
pub struct ListVisibleModelsService {
    deps: ListVisibleModelsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListVisibleModelsService {
    pub fn new(deps: ListVisibleModelsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListVisibleModelsServiceResponse, DomainError> {
        let settings = self.deps.settings.get().await?;
        let models = self.deps.all.execute().await?;
        Ok(ListVisibleModelsServiceResponse {
            models: FilterVisibleModelsService::new()
                .execute(FilterVisibleModelsServiceRequest {
                    models: &models.models,
                    hidden: &settings.hidden_models,
                })
                .models,
        })
    }
}

#[cfg(test)]
#[path = "list_visible_models_service_tests.rs"]
mod tests;
