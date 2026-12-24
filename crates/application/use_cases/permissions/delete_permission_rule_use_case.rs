use crate::request::DeletePermissionRuleUseCaseRequest;
use cyrano_domain::repositories::PermissionRuleRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`DeletePermissionRuleUseCase`] needs.
pub struct DeletePermissionRuleUseCaseDeps {
    pub rules: Arc<dyn PermissionRuleRepository>,
}

pub struct DeletePermissionRuleUseCase {
    deps: DeletePermissionRuleUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl DeletePermissionRuleUseCase {
    pub fn new(deps: DeletePermissionRuleUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: DeletePermissionRuleUseCaseRequest) -> Result<(), DomainError> {
        let DeletePermissionRuleUseCaseRequest { id } = request;
        self.deps.rules.delete(id).await.map_err(DomainError::from)
    }
}

#[cfg(test)]
#[path = "delete_permission_rule_use_case_tests.rs"]
mod tests;
