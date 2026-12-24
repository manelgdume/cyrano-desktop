use crate::request::{
    AnnounceChangesServiceRequest, CommitChangesUseCaseRequest, ResolveRepoDirServiceRequest,
};
use crate::response::CommitChangesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::entities::{Commit, GitPaths, RepoStatus};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    AmendCommit, AmendCommitInput, CreateCommit, CreateCommitInput, GetRepoStatus, PushBranch, StageFiles,
};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`CommitChangesUseCase`] needs.
pub struct CommitChangesUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub stage: Arc<dyn StageFiles>,
    pub commit: Arc<dyn CreateCommit>,
    pub amend: Arc<dyn AmendCommit>,
    pub push: Arc<dyn PushBranch>,
}

/// "Commit", "Commit all", "Commit & push" and "Amend". A new commit takes everything when
/// nothing is staged; amending never adds unstaged changes unless asked for all.
pub struct CommitChangesUseCase {
    deps: CommitChangesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl CommitChangesUseCase {
    pub fn new(deps: CommitChangesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: CommitChangesUseCaseRequest,
    ) -> Result<CommitChangesUseCaseResponse, DomainError> {
        let CommitChangesUseCaseRequest {
            target,
            message,
            all,
            amend,
            signoff,
            push,
        } = input;
        let message = message.trim();
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let status = self.deps.get_status.execute(&dir).await?;
        let commit = if amend {
            self.amend_last(&dir, message, all, status).await?
        } else {
            self.commit_new(&dir, message, all, signoff, status).await?
        };
        // The commit is made: a failed push is reported with it, not as a failed commit.
        let push_error = if push {
            self.deps.push.execute(&dir).await.err().map(|e| e.to_string())
        } else {
            None
        };
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        Ok(CommitChangesUseCaseResponse { commit, push_error })
    }
}

impl CommitChangesUseCase {
    async fn commit_new(
        &self,
        dir: &str,
        message: &str,
        all: bool,
        signoff: bool,
        status: RepoStatus,
    ) -> Result<Commit, DomainError> {
        if message.is_empty() {
            return Err(GitError::InvalidValue {
                field: "commit.message",
                reason: "must not be empty".into(),
            }
            .into());
        }
        if status.changes.is_empty() {
            return Err(Self::nothing("there is nothing to commit"));
        }
        if all || !status.has_staged() {
            self.stage_all(dir, status).await?;
        }
        let input = CreateCommitInput {
            dir,
            message,
            signoff,
        };
        Ok(self.deps.commit.execute(input).await?)
    }

    async fn amend_last(
        &self,
        dir: &str,
        message: &str,
        all: bool,
        status: RepoStatus,
    ) -> Result<Commit, DomainError> {
        let message = (!message.is_empty()).then_some(message);
        let adds = status.has_staged() || (all && !status.changes.is_empty());
        if message.is_none() && !adds {
            return Err(Self::nothing(
                "stage the changes to add to the last commit, or write its new message",
            ));
        }
        if all {
            self.stage_all(dir, status).await?;
        }
        Ok(self.deps.amend.execute(AmendCommitInput { dir, message }).await?)
    }

    fn nothing(reason: &str) -> DomainError {
        GitError::InvalidValue {
            field: "commit",
            reason: reason.into(),
        }
        .into()
    }

    async fn stage_all(&self, dir: &str, status: RepoStatus) -> Result<(), DomainError> {
        // Staged paths are left out: git refuses one whose deletion is staged.
        let paths: Vec<String> = status
            .changes
            .into_iter()
            .filter(|change| !change.staged)
            .map(|change| change.path)
            .collect();
        if !paths.is_empty() {
            self.deps.stage.execute(GitPaths { dir, paths: &paths }).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "commit_changes_use_case_tests.rs"]
mod tests;
