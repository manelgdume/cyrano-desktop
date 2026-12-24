use crate::request::{
    AnnounceChangesServiceRequest, ResolveOperationUseCaseRequest, ResolveRepoDirServiceRequest,
};
use crate::response::ResolveOperationUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    AbortOperation, AbortOperationInput, ContinueOperation, ContinueOperationInput, GetRepoStatus,
};
use cyrano_domain::value_objects::{OperationAction, RepoOperation};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResolveOperationUseCase`] needs.
pub struct ResolveOperationUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub resume: Arc<dyn ContinueOperation>,
    pub abort: Arc<dyn AbortOperation>,
}

/// Finishes or aborts a merge, rebase, cherry-pick or revert that stopped at a conflict.
pub struct ResolveOperationUseCase {
    deps: ResolveOperationUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ResolveOperationUseCase {
    pub fn new(deps: ResolveOperationUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ResolveOperationUseCaseRequest,
    ) -> Result<ResolveOperationUseCaseResponse, DomainError> {
        let ResolveOperationUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let Some(operation) = self.deps.get_status.execute(&dir).await?.operation else {
            return Err(GitError::InvalidValue {
                field: "operation",
                reason: "there is no merge or rebase in progress".into(),
            }
            .into());
        };
        let done = self.run(action, &dir, operation).await;
        // Going on can stop at the next conflict, with other files changed.
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        done?;
        let status = self.deps.get_status.execute(&dir).await?;
        Ok(ResolveOperationUseCaseResponse { status })
    }
}

impl ResolveOperationUseCase {
    async fn run(&self, action: OperationAction, dir: &str, operation: RepoOperation) -> GitResult<()> {
        match action {
            OperationAction::Continue => {
                self.deps
                    .resume
                    .execute(ContinueOperationInput { dir, operation })
                    .await
            }
            OperationAction::Abort => {
                self.deps
                    .abort
                    .execute(AbortOperationInput { dir, operation })
                    .await
            }
        }
    }
}

#[cfg(test)]
#[path = "resolve_operation_use_case_tests.rs"]
mod tests;
