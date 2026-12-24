use crate::response::ListPluginsUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListPluginStatusesService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListPluginsUseCase`] needs.
pub struct ListPluginsUseCaseDeps {
    pub statuses: Arc<ListPluginStatusesService>,
}

/// Every plugin and its server.
pub struct ListPluginsUseCase {
    deps: ListPluginsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListPluginsUseCase {
    pub fn new(deps: ListPluginsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListPluginsUseCaseResponse, DomainError> {
        let plugins = self.deps.statuses.execute().await?.statuses;
        Ok(ListPluginsUseCaseResponse { plugins })
    }
}

#[cfg(test)]
#[path = "list_plugins_use_case_tests.rs"]
mod tests;
