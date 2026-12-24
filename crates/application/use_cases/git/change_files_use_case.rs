use crate::request::{
    AnnounceChangesServiceRequest, ChangeFilesUseCaseRequest, ResolveRepoDirServiceRequest,
};
use crate::response::ChangeFilesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::entities::GitPaths;
use cyrano_domain::ports::{DiscardFiles, GetRepoStatus, StageFiles, UnstageFiles};
use cyrano_domain::request::ResolvePathServiceRequest;
use cyrano_domain::services::ResolvePathService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageAction {
    Stage,
    Unstage,
    Discard,
}

/// What [`ChangeFilesUseCase`] needs.
pub struct ChangeFilesUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub stage: Arc<dyn StageFiles>,
    pub unstage: Arc<dyn UnstageFiles>,
    pub discard: Arc<dyn DiscardFiles>,
}

/// Stage, unstage or discard files in the Changes tab.
pub struct ChangeFilesUseCase {
    deps: ChangeFilesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ChangeFilesUseCase {
    pub fn new(deps: ChangeFilesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: ChangeFilesUseCaseRequest,
    ) -> Result<ChangeFilesUseCaseResponse, DomainError> {
        let ChangeFilesUseCaseRequest {
            target,
            action,
            paths,
        } = input;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let paths = if paths.is_empty() {
            self.every_path_for(&dir, action).await?
        } else {
            paths
        };
        Self::ensure_inside_repo(&dir, &paths)?;
        let files = GitPaths {
            dir: &dir,
            paths: &paths,
        };
        let applied = self.apply(action, files).await;
        // Also when it fails: some of the files may have changed.
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        applied?;
        let status = self.deps.get_status.execute(&dir).await?;
        Ok(ChangeFilesUseCaseResponse { status })
    }
}

impl ChangeFilesUseCase {
    /// No paths means every file the action applies to: unstaged ones to stage or discard,
    /// staged ones to unstage.
    async fn every_path_for(&self, dir: &str, action: StageAction) -> Result<Vec<String>, DomainError> {
        let status = self.deps.get_status.execute(dir).await?;
        let mut paths: Vec<String> = status
            .changes
            .into_iter()
            .filter(|change| match action {
                StageAction::Stage | StageAction::Discard => !change.staged,
                StageAction::Unstage => change.staged,
            })
            .map(|change| change.path)
            .collect();
        paths.dedup();
        Ok(paths)
    }

    /// Refuses paths that point outside the repository.
    fn ensure_inside_repo(dir: &str, paths: &[String]) -> Result<(), DomainError> {
        let resolve = ResolvePathService::new();
        for path in paths {
            resolve.execute(ResolvePathServiceRequest { root: dir, path })?;
        }
        Ok(())
    }

    /// Git would take no files as every one, or as an error.
    async fn apply(&self, action: StageAction, files: GitPaths<'_>) -> Result<(), DomainError> {
        if files.paths.is_empty() {
            return Ok(());
        }
        match action {
            StageAction::Stage => self.deps.stage.execute(files).await,
            StageAction::Unstage => self.deps.unstage.execute(files).await,
            StageAction::Discard => self.deps.discard.execute(files).await,
        }?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "change_files_use_case_tests.rs"]
mod tests;
