use crate::request::ResolvePermissionUseCaseRequest;
use cyrano_domain::exceptions::PermissionError;
use cyrano_domain::ports::{AnswerPermissionRequest, AnswerPermissionRequestInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResolvePermissionUseCase`] needs.
pub struct ResolvePermissionUseCaseDeps {
    pub answer: Arc<dyn AnswerPermissionRequest>,
}

/// Answers a PermissionCard. The waiting tool call stores an "always allow" rule if asked.
pub struct ResolvePermissionUseCase {
    deps: ResolvePermissionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ResolvePermissionUseCase {
    pub fn new(deps: ResolvePermissionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub fn execute(&self, input: ResolvePermissionUseCaseRequest) -> Result<(), DomainError> {
        self.deps
            .answer
            .execute(AnswerPermissionRequestInput {
                id: input.id,
                decision: input.decision,
            })
            .map(|_| ())
            .ok_or_else(|| DomainError::from(PermissionError::RequestNotFound(input.id.to_string())))
    }
}

#[cfg(test)]
#[path = "resolve_permission_use_case_tests.rs"]
mod tests;
