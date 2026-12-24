use crate::response::ListSessionsUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListSessionOverviewsService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListSessionsUseCase`] needs.
pub struct ListSessionsUseCaseDeps {
    pub list_overviews: Arc<ListSessionOverviewsService>,
}

/// Sessions shown in the sidebar and the sessions manager (archived ones excluded).
pub struct ListSessionsUseCase {
    deps: ListSessionsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListSessionsUseCase {
    pub fn new(deps: ListSessionsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListSessionsUseCaseResponse, DomainError> {
        let sessions = self.deps.list_overviews.execute().await?.sessions;
        Ok(ListSessionsUseCaseResponse { sessions })
    }
}

#[cfg(test)]
#[path = "list_sessions_use_case_tests.rs"]
mod tests;
