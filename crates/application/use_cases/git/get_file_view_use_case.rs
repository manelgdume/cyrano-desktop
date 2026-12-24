use crate::request::{GetFileViewUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::GetFileViewUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::entities::{FileDiff, FileVersions, WorkspacePath};
use cyrano_domain::ports::{GetFileVersions, GetFileVersionsInput, IsRepository, ReadFile};
use cyrano_domain::request::{
    CalculateLineDiffServiceRequest, GetRelativePathServiceRequest, ResolvePathServiceRequest,
};
use cyrano_domain::services::{CalculateLineDiffService, GetRelativePathService, ResolvePathService};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetFileViewUseCase`] needs.
pub struct GetFileViewUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub get_file_versions: Arc<dyn GetFileVersions>,
    pub read_file: Arc<dyn ReadFile>,
}

/// The file viewer: a file's versions and its staged and unstaged diffs.
pub struct GetFileViewUseCase {
    deps: GetFileViewUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetFileViewUseCase {
    pub fn new(deps: GetFileViewUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: GetFileViewUseCaseRequest,
    ) -> Result<GetFileViewUseCaseResponse, DomainError> {
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target: input.target })
            .await?
            .dir;
        let (absolute, relative) = Self::resolve_file(&dir, &input.path)?;
        let versions = self.read_versions(&dir, &absolute, &relative).await?;
        let (staged, unstaged) = Self::staged_and_unstaged(&versions);
        Ok(GetFileViewUseCaseResponse {
            path: relative,
            staged,
            unstaged,
            versions,
        })
    }
}

impl GetFileViewUseCase {
    /// The file's absolute path (kept inside `dir`) and its path relative to `dir`.
    fn resolve_file(dir: &str, path: &str) -> Result<(String, String), DomainError> {
        let absolute = ResolvePathService::new()
            .execute(ResolvePathServiceRequest { root: dir, path })?
            .path;
        let relative = GetRelativePathService::new()
            .execute(GetRelativePathServiceRequest {
                root: dir,
                path: &absolute,
            })
            .path;
        Ok((absolute, relative))
    }

    /// HEAD, index and working copy in a repository; outside one, only the working copy.
    async fn read_versions(
        &self,
        dir: &str,
        absolute: &str,
        relative: &str,
    ) -> Result<FileVersions, DomainError> {
        if self.deps.is_repository.execute(dir).await? {
            return Ok(self
                .deps
                .get_file_versions
                .execute(GetFileVersionsInput { dir, path: relative })
                .await?);
        }
        Ok(FileVersions {
            worktree: self
                .deps
                .read_file
                .execute(WorkspacePath {
                    root: dir,
                    path: absolute,
                })
                .await
                .ok(),
            ..FileVersions::default()
        })
    }

    /// HEAD → index (staged) and index → working copy (unstaged). A file that is not in the
    /// index is new, or its deletion is staged.
    fn staged_and_unstaged(versions: &FileVersions) -> (FileDiff, FileDiff) {
        let head = versions.head.clone().unwrap_or_default();
        let index = versions.index.clone().unwrap_or_default();
        let work = versions.worktree.clone().unwrap_or_default();
        (Self::diff(&head, &index), Self::diff(&index, &work))
    }

    fn diff(old: &str, new: &str) -> FileDiff {
        CalculateLineDiffService::new()
            .execute(CalculateLineDiffServiceRequest { old, new, context: 3 })
            .diff
    }
}

#[cfg(test)]
#[path = "get_file_view_use_case_tests.rs"]
mod tests;
