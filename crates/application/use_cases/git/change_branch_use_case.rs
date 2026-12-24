use crate::request::{
    AnnounceChangesServiceRequest, ChangeBranchUseCaseRequest, GitTarget, ResolveRepoDirServiceRequest,
};
use crate::response::ChangeBranchUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    DeleteBranch, DeleteBranchInput, DeleteRemoteBranch, DeleteRemoteBranchInput, GetRepoStatus, MergeBranch,
    MergeBranchInput, RebaseBranch, RebaseBranchInput, RenameBranch, RenameBranchInput,
};
use cyrano_domain::value_objects::{BranchAction, BranchName, Deletion};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ChangeBranchUseCase`] needs.
pub struct ChangeBranchUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub merge: Arc<dyn MergeBranch>,
    pub rebase: Arc<dyn RebaseBranch>,
    pub rename: Arc<dyn RenameBranch>,
    pub delete: Arc<dyn DeleteBranch>,
    pub delete_remote: Arc<dyn DeleteRemoteBranch>,
}

/// Merges, rebases, renames and deletes branches. An agent's branch keeps its name: its session
/// is tied to it.
pub struct ChangeBranchUseCase {
    deps: ChangeBranchUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ChangeBranchUseCase {
    pub fn new(deps: ChangeBranchUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ChangeBranchUseCaseRequest,
    ) -> Result<ChangeBranchUseCaseResponse, DomainError> {
        let ChangeBranchUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        if matches!(action, BranchAction::Rename { .. }) && self.is_worktree(target, &dir).await? {
            return Err(GitError::InvalidValue {
                field: "branch",
                reason: "an agent works on this branch, so its name can't change".into(),
            }
            .into());
        }
        let done = self.apply(&dir, action).await;
        // A merge that stops at a conflict has changed files.
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        let kept = done? == Some(Deletion::Kept);
        let status = self.deps.get_status.execute(&dir).await?;
        Ok(ChangeBranchUseCaseResponse { status, kept })
    }
}

impl ChangeBranchUseCase {
    /// What became of the branch, for the action that deletes one here.
    async fn apply(&self, dir: &str, action: BranchAction) -> Result<Option<Deletion>, DomainError> {
        match action {
            BranchAction::Merge { branch } => {
                let branch = &Self::name("branch", &branch)?;
                self.deps.merge.execute(MergeBranchInput { dir, branch }).await?;
            }
            BranchAction::Rebase { onto } => {
                let onto = &Self::name("branch", &onto)?;
                self.deps.rebase.execute(RebaseBranchInput { dir, onto }).await?;
            }
            BranchAction::Rename { name } => {
                let name = &Self::name("branch", &name)?;
                self.deps.rename.execute(RenameBranchInput { dir, name }).await?;
            }
            BranchAction::Delete { branch, force } => {
                let branch = &Self::name("branch", &branch)?;
                let deletion = self
                    .deps
                    .delete
                    .execute(DeleteBranchInput { dir, branch, force })
                    .await?;
                return Ok(Some(deletion));
            }
            BranchAction::DeleteRemote { branch } => {
                let branch = &Self::name("branch", &branch)?;
                self.deps
                    .delete_remote
                    .execute(DeleteRemoteBranchInput { dir, branch })
                    .await?;
            }
        }
        Ok(None)
    }

    /// Whether `dir` is a session's worktree and not the project's folder.
    async fn is_worktree(&self, target: GitTarget, dir: &str) -> Result<bool, DomainError> {
        if target.session_id.is_none() {
            return Ok(false);
        }
        let target = GitTarget {
            session_id: None,
            ..target
        };
        let project = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?;
        Ok(project.dir != dir)
    }

    /// A name git cannot read as an option.
    fn name(field: &'static str, name: &str) -> Result<String, DomainError> {
        let reason = format!("\"{name}\" is not a valid name");
        let parsed = BranchName::parse(name).ok_or(GitError::InvalidValue { field, reason })?;
        Ok(parsed.into_string())
    }
}

#[cfg(test)]
#[path = "change_branch_use_case_tests.rs"]
mod tests;
