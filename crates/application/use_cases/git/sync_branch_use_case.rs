use crate::request::{AnnounceChangesServiceRequest, ResolveRepoDirServiceRequest, SyncBranchUseCaseRequest};
use crate::response::SyncBranchUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    FetchRemote, FetchRemoteInput, ForcePushBranch, GetRepoStatus, PullBranch, PullBranchInput, PullFrom,
    PullFromInput, PushBranch, PushToRemote, PushToRemoteInput,
};
use cyrano_domain::value_objects::{BranchName, FetchScope, SyncAction};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`SyncBranchUseCase`] needs.
pub struct SyncBranchUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub fetch: Arc<dyn FetchRemote>,
    pub pull: Arc<dyn PullBranch>,
    pub pull_from: Arc<dyn PullFrom>,
    pub push: Arc<dyn PushBranch>,
    pub push_to: Arc<dyn PushToRemote>,
    pub force_push: Arc<dyn ForcePushBranch>,
}

/// Every way to fetch, pull and push, and "Sync" (pull, rebasing, then push).
pub struct SyncBranchUseCase {
    deps: SyncBranchUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SyncBranchUseCase {
    pub fn new(deps: SyncBranchUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: SyncBranchUseCaseRequest,
    ) -> Result<SyncBranchUseCaseResponse, DomainError> {
        let SyncBranchUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let done = self.apply(&dir, action).await;
        // Even a failure may have changed files: a pull that stops at a conflict.
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        done?;
        let status = self.deps.get_status.execute(&dir).await?;
        Ok(SyncBranchUseCaseResponse { status })
    }
}

impl SyncBranchUseCase {
    async fn apply(&self, dir: &str, action: SyncAction) -> Result<(), DomainError> {
        match action {
            SyncAction::Fetch => self.fetch(dir, FetchScope::Upstream).await?,
            SyncAction::FetchPrune => self.fetch(dir, FetchScope::Pruned).await?,
            SyncAction::FetchAll => self.fetch(dir, FetchScope::All).await?,
            SyncAction::Pull => self.pull(PullBranchInput { dir, rebase: false }).await?,
            SyncAction::PullRebase => self.pull(PullBranchInput { dir, rebase: true }).await?,
            SyncAction::PullFrom { branch } => {
                let branch = &Self::name("branch", &branch)?;
                self.deps.pull_from.execute(PullFromInput { dir, branch }).await?;
            }
            SyncAction::Push => self.deps.push.execute(dir).await?,
            SyncAction::PushTo { remote } => {
                let remote = &Self::name("remote", &remote)?;
                self.deps
                    .push_to
                    .execute(PushToRemoteInput { dir, remote })
                    .await?;
            }
            SyncAction::ForcePush => self.deps.force_push.execute(dir).await?,
            SyncAction::Sync => {
                if self.has_upstream(dir).await? {
                    self.pull(PullBranchInput { dir, rebase: true }).await?;
                }
                self.deps.push.execute(dir).await?;
            }
        }
        Ok(())
    }

    async fn fetch(&self, dir: &str, scope: FetchScope) -> Result<(), DomainError> {
        let scope = &scope;
        Ok(self.deps.fetch.execute(FetchRemoteInput { dir, scope }).await?)
    }

    async fn pull(&self, input: PullBranchInput<'_>) -> Result<(), DomainError> {
        if !self.has_upstream(input.dir).await? {
            return Err(GitError::InvalidValue {
                field: "branch",
                reason: "it has no remote branch to pull from; push it first".into(),
            }
            .into());
        }
        Ok(self.deps.pull.execute(input).await?)
    }

    /// A name git cannot read as an option.
    fn name(field: &'static str, name: &str) -> Result<String, DomainError> {
        let reason = format!("\"{name}\" is not a valid name");
        let parsed = BranchName::parse(name).ok_or(GitError::InvalidValue { field, reason })?;
        Ok(parsed.into_string())
    }

    async fn has_upstream(&self, dir: &str) -> Result<bool, DomainError> {
        Ok(self.deps.get_status.execute(dir).await?.upstream.is_some())
    }
}

#[cfg(test)]
#[path = "sync_branch_use_case_tests.rs"]
mod tests;
