use crate::response::ListGitOutputUseCaseResponse;
use cyrano_domain::ports::ListGitOutput;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListGitOutputUseCase`] needs.
pub struct ListGitOutputUseCaseDeps {
    pub list: Arc<dyn ListGitOutput>,
}

/// The git output: the latest commands the app ran, and what git said.
pub struct ListGitOutputUseCase {
    deps: ListGitOutputUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListGitOutputUseCase {
    pub fn new(deps: ListGitOutputUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListGitOutputUseCaseResponse, DomainError> {
        let records = self.deps.list.execute().await?;
        Ok(ListGitOutputUseCaseResponse { records })
    }
}

#[cfg(test)]
#[path = "list_git_output_use_case_tests.rs"]
mod tests;
