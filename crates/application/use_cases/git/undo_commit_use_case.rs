use crate::request::{AnnounceChangesServiceRequest, ResolveRepoDirServiceRequest, UndoCommitUseCaseRequest};
use crate::response::UndoCommitUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::ports::{GetRepoStatus, UndoCommit};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`UndoCommitUseCase`] needs.
pub struct UndoCommitUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub undo: Arc<dyn UndoCommit>,
}

/// "Undo last commit": its changes stay staged and its message comes back to be edited.
pub struct UndoCommitUseCase {
    deps: UndoCommitUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl UndoCommitUseCase {
    pub fn new(deps: UndoCommitUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: UndoCommitUseCaseRequest,
    ) -> Result<UndoCommitUseCaseResponse, DomainError> {
        let UndoCommitUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let message = self.deps.undo.execute(&dir).await?;
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        let status = self.deps.get_status.execute(&dir).await?;
        Ok(UndoCommitUseCaseResponse { message, status })
    }
}

#[cfg(test)]
#[path = "undo_commit_use_case_tests.rs"]
mod tests;
