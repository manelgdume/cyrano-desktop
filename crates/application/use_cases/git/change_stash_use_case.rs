use crate::request::{
    AnnounceChangesServiceRequest, ChangeStashUseCaseRequest, ResolveRepoDirServiceRequest,
};
use crate::response::ChangeStashUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    ApplyStash, ApplyStashInput, ClearStashes, DropStash, DropStashInput, GetRepoStatus, ListStashes,
    PopStash, PopStashInput, SaveStash, SaveStashInput,
};
use cyrano_domain::value_objects::{ChangeKind, StashAction, StashScope};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ChangeStashUseCase`] needs.
pub struct ChangeStashUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub list_stashes: Arc<dyn ListStashes>,
    pub save: Arc<dyn SaveStash>,
    pub apply: Arc<dyn ApplyStash>,
    pub pop: Arc<dyn PopStash>,
    pub drop: Arc<dyn DropStash>,
    pub clear: Arc<dyn ClearStashes>,
}

/// Sets changes aside, brings them back, or forgets them.
pub struct ChangeStashUseCase {
    deps: ChangeStashUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ChangeStashUseCase {
    pub fn new(deps: ChangeStashUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ChangeStashUseCaseRequest,
    ) -> Result<ChangeStashUseCaseResponse, DomainError> {
        let ChangeStashUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let done = self.change(&dir, action).await;
        // A stash that conflicts still leaves its changes in the files.
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        done?;
        let status = self.deps.get_status.execute(&dir).await?;
        let stashes = self.deps.list_stashes.execute(&dir).await?;
        Ok(ChangeStashUseCaseResponse { status, stashes })
    }
}

impl ChangeStashUseCase {
    async fn change(&self, dir: &str, action: StashAction) -> Result<(), DomainError> {
        match action {
            StashAction::Save { message, scope } => {
                // Git calls this a success and saves nothing.
                if !self.has_changes(dir, scope).await? {
                    return Err(GitError::InvalidValue {
                        field: "stash",
                        reason: "there are no changes to stash".into(),
                    }
                    .into());
                }
                let message = message.as_deref().map(str::trim).filter(|text| !text.is_empty());
                self.deps
                    .save
                    .execute(SaveStashInput { dir, message, scope })
                    .await?;
            }
            StashAction::Apply { id } => self.deps.apply.execute(ApplyStashInput { dir, id: &id }).await?,
            StashAction::Pop { id } => self.deps.pop.execute(PopStashInput { dir, id: &id }).await?,
            StashAction::Drop { id } => self.deps.drop.execute(DropStashInput { dir, id: &id }).await?,
            StashAction::Clear => self.deps.clear.execute(dir).await?,
        }
        Ok(())
    }

    async fn has_changes(&self, dir: &str, scope: StashScope) -> Result<bool, DomainError> {
        let status = self.deps.get_status.execute(dir).await?;
        Ok(status.changes.iter().any(|change| match scope {
            StashScope::Tracked => change.kind != ChangeKind::Untracked,
            StashScope::All => true,
            StashScope::Staged => change.staged,
        }))
    }
}

#[cfg(test)]
#[path = "change_stash_use_case_tests.rs"]
mod tests;
