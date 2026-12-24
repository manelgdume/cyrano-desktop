use crate::request::{ResolveGitDirServiceRequest, ResolveRepoDirServiceRequest};
use crate::response::ResolveRepoDirServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::IsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResolveRepoDirService`] needs.
pub struct ResolveRepoDirServiceDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
}

/// Like [`ResolveGitDirService`], but fails when the directory is not a git repository.
pub struct ResolveRepoDirService {
    deps: ResolveRepoDirServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ResolveRepoDirService {
    pub fn new(deps: ResolveRepoDirServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ResolveRepoDirServiceRequest,
    ) -> Result<ResolveRepoDirServiceResponse, DomainError> {
        let ResolveRepoDirServiceRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?;
        if !self.deps.is_repository.execute(&dir.dir).await? {
            return Err(GitError::InvalidValue {
                field: "project",
                reason: "this folder is not a git repository".into(),
            }
            .into());
        }
        Ok(ResolveRepoDirServiceResponse { dir: dir.dir })
    }
}

#[cfg(test)]
#[path = "resolve_repo_dir_service_tests.rs"]
mod tests;
