use crate::request::{
    AnnounceChangesServiceRequest, ChangeWorktreeUseCaseRequest, ListRepoWorktreesServiceRequest,
    ResolveRepoDirServiceRequest,
};
use crate::response::ChangeWorktreeUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ListRepoWorktreesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    CreateWorktree, CreateWorktreeInput, DeleteWorktree, DeleteWorktreeInput, GetRepoStatus,
};
use cyrano_domain::value_objects::{BranchName, Deletion, WorktreeAction};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ChangeWorktreeUseCase`] needs.
pub struct ChangeWorktreeUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub list: Arc<ListRepoWorktreesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub create: Arc<dyn CreateWorktree>,
    pub delete: Arc<dyn DeleteWorktree>,
}

/// Creates and deletes worktrees. The repository's own folder, the project's and the ones agents
/// work in can't be deleted from here.
pub struct ChangeWorktreeUseCase {
    deps: ChangeWorktreeUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ChangeWorktreeUseCase {
    pub fn new(deps: ChangeWorktreeUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ChangeWorktreeUseCaseRequest,
    ) -> Result<ChangeWorktreeUseCaseResponse, DomainError> {
        let ChangeWorktreeUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let kept = match action {
            WorktreeAction::Create { path, branch } => {
                self.create_at(&dir, path.trim(), &branch).await?;
                false
            }
            WorktreeAction::Delete { path, force } => {
                self.delete_at(&dir, &path, force).await? == Deletion::Kept
            }
        };
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        let request = ListRepoWorktreesServiceRequest { dir: &dir };
        let worktrees = self.deps.list.execute(request).await?.worktrees;
        Ok(ChangeWorktreeUseCaseResponse { worktrees, kept })
    }
}

impl ChangeWorktreeUseCase {
    async fn create_at(&self, dir: &str, path: &str, branch: &str) -> Result<(), DomainError> {
        let branch = BranchName::parse(branch)
            .ok_or_else(|| Self::invalid(format!("\"{branch}\" is not a valid branch name")))?;
        if path.is_empty() || path.starts_with('-') {
            return Err(Self::invalid("it needs a folder".into()));
        }
        self.deps
            .create
            .execute(CreateWorktreeInput {
                repo: dir,
                path,
                branch: branch.as_str(),
                start: None,
            })
            .await?;
        Ok(())
    }

    /// One with changes is kept, unless forced.
    async fn delete_at(&self, dir: &str, path: &str, force: bool) -> Result<Deletion, DomainError> {
        let request = ListRepoWorktreesServiceRequest { dir };
        let worktrees = self.deps.list.execute(request).await?.worktrees;
        let found = worktrees
            .iter()
            .find(|listed| listed.worktree.is_at(path))
            .ok_or_else(|| Self::invalid(format!("there is none at {path}")))?;
        if found.worktree.main || found.worktree.is_at(dir) {
            return Err(Self::invalid("this folder is the project itself".into()));
        }
        if found.session_id.is_some() {
            return Err(Self::invalid(
                "an agent works in it; delete its session instead".into(),
            ));
        }
        let path = found.worktree.path.as_str();
        let status = self.deps.get_status.execute(path).await;
        if !force && !status.is_ok_and(|status| status.changes.is_empty()) {
            return Ok(Deletion::Kept);
        }
        self.deps
            .delete
            .execute(DeleteWorktreeInput {
                repo: dir,
                path,
                force,
            })
            .await?;
        Ok(Deletion::Done)
    }

    fn invalid(reason: String) -> DomainError {
        GitError::InvalidValue {
            field: "worktree",
            reason,
        }
        .into()
    }
}

#[cfg(test)]
#[path = "change_worktree_use_case_tests.rs"]
mod tests;
