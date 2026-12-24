use crate::response::GetSettingsUseCaseResponse;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetSettingsUseCase`] needs.
pub struct GetSettingsUseCaseDeps {
    pub settings: Arc<dyn SettingsRepository>,
}

pub struct GetSettingsUseCase {
    deps: GetSettingsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetSettingsUseCase {
    pub fn new(deps: GetSettingsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<GetSettingsUseCaseResponse, DomainError> {
        self.deps
            .settings
            .get()
            .await
            .map_err(DomainError::from)
            .map(|settings| GetSettingsUseCaseResponse { settings })
    }
}

#[cfg(test)]
#[path = "get_settings_use_case_tests.rs"]
mod tests;
