use crate::request::GetSessionHistoryUseCaseRequest;
use crate::response::GetSessionHistoryUseCaseResponse;
use cyrano_domain::ports::ListPendingPermissions;
use cyrano_domain::repositories::{MessageRepository, ToolCallRepository};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetSessionHistoryUseCase`] needs.
pub struct GetSessionHistoryUseCaseDeps {
    pub messages: Arc<dyn MessageRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub pending: Arc<dyn ListPendingPermissions>,
}

/// Everything the feed of a session shows.
pub struct GetSessionHistoryUseCase {
    deps: GetSessionHistoryUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetSessionHistoryUseCase {
    pub fn new(deps: GetSessionHistoryUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetSessionHistoryUseCaseRequest,
    ) -> Result<GetSessionHistoryUseCaseResponse, DomainError> {
        let GetSessionHistoryUseCaseRequest { session_id } = request;
        let pending = self.deps.pending.execute(session_id);
        Ok(GetSessionHistoryUseCaseResponse {
            messages: self.deps.messages.list_by_session(session_id).await?,
            tool_calls: self.deps.tool_calls.list_by_session(session_id).await?,
            pending,
        })
    }
}

#[cfg(test)]
#[path = "get_session_history_use_case_tests.rs"]
mod tests;
