use crate::response::ListInboxUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListSessionOverviewsService;
use cyrano_domain::request::GetInboxPriorityServiceRequest;
use cyrano_domain::services::GetInboxPriorityService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListInboxUseCase`] needs.
pub struct ListInboxUseCaseDeps {
    pub list_overviews: Arc<ListSessionOverviewsService>,
}

/// Sessions that need the user, most urgent first.
pub struct ListInboxUseCase {
    deps: ListInboxUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListInboxUseCase {
    pub fn new(deps: ListInboxUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListInboxUseCaseResponse, DomainError> {
        Ok(ListInboxUseCaseResponse {
            sessions: GetInboxPriorityService::new()
                .execute(GetInboxPriorityServiceRequest {
                    sessions: self.deps.list_overviews.execute().await?.sessions,
                })
                .sessions,
        })
    }
}

#[cfg(test)]
#[path = "list_inbox_use_case_tests.rs"]
mod tests;
