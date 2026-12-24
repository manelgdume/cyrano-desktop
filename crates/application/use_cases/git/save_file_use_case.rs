use crate::request::{AnnounceChangesServiceRequest, ResolveGitDirServiceRequest, SaveFileUseCaseRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveGitDirService};
use cyrano_domain::ports::{WriteFile, WriteFileInput};
use cyrano_domain::request::ResolvePathServiceRequest;
use cyrano_domain::services::ResolvePathService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`SaveFileUseCase`] needs.
pub struct SaveFileUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub write_file: Arc<dyn WriteFile>,
}

/// "Save" in the file viewer's edit mode.
pub struct SaveFileUseCase {
    deps: SaveFileUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SaveFileUseCase {
    pub fn new(deps: SaveFileUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, input: SaveFileUseCaseRequest) -> Result<(), DomainError> {
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target: input.target })
            .await?;
        let file = ResolvePathService::new().execute(ResolvePathServiceRequest {
            root: &dir.dir,
            path: &input.path,
        })?;
        self.deps
            .write_file
            .execute(WriteFileInput {
                root: &dir.dir,
                path: &file.path,
                content: &input.content,
            })
            .await?;
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target: input.target });
        Ok(())
    }
}

#[cfg(test)]
#[path = "save_file_use_case_tests.rs"]
mod tests;
