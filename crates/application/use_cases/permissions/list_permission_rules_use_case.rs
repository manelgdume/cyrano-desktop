use crate::response::ListPermissionRulesUseCaseResponse;
use cyrano_domain::repositories::PermissionRuleRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListPermissionRulesUseCase`] needs.
pub struct ListPermissionRulesUseCaseDeps {
    pub rules: Arc<dyn PermissionRuleRepository>,
}

pub struct ListPermissionRulesUseCase {
    deps: ListPermissionRulesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListPermissionRulesUseCase {
    pub fn new(deps: ListPermissionRulesUseCaseDeps) -> Self {
        Self { deps }
    }

    /// The allowlist, shared by every project.
    pub async fn execute(&self) -> Result<ListPermissionRulesUseCaseResponse, DomainError> {
        let rules = self.deps.rules.list().await?;
        Ok(ListPermissionRulesUseCaseResponse { rules })
    }
}

#[cfg(test)]
#[path = "list_permission_rules_use_case_tests.rs"]
mod tests;
