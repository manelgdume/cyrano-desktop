use crate::request::{
    AnnounceChangesServiceRequest, ChangeRemoteUseCaseRequest, ResolveRepoDirServiceRequest,
};
use crate::response::ChangeRemoteUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    CreateRemote, CreateRemoteInput, DeleteRemote, DeleteRemoteInput, FetchRemote, FetchRemoteInput,
    ListRemotes,
};
use cyrano_domain::value_objects::{BranchName, FetchScope, RemoteAction};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ChangeRemoteUseCase`] needs.
pub struct ChangeRemoteUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub list: Arc<dyn ListRemotes>,
    pub add: Arc<dyn CreateRemote>,
    pub remove: Arc<dyn DeleteRemote>,
    pub fetch: Arc<dyn FetchRemote>,
}

/// Adds a remote, fetching its branches, or forgets one.
pub struct ChangeRemoteUseCase {
    deps: ChangeRemoteUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ChangeRemoteUseCase {
    pub fn new(deps: ChangeRemoteUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ChangeRemoteUseCaseRequest,
    ) -> Result<ChangeRemoteUseCaseResponse, DomainError> {
        let ChangeRemoteUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let fetch_error = match action {
            RemoteAction::Add { name, url } => self.add_and_fetch(&dir, &name, &url).await?,
            RemoteAction::Remove { name } => {
                let name = &Self::name("remote", &name)?;
                self.deps
                    .remove
                    .execute(DeleteRemoteInput { dir: &dir, name })
                    .await?;
                None
            }
        };
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        let remotes = self.deps.list.execute(&dir).await?;
        Ok(ChangeRemoteUseCaseResponse { remotes, fetch_error })
    }
}

impl ChangeRemoteUseCase {
    /// Why the fetch failed, if it did: the remote stays.
    async fn add_and_fetch(&self, dir: &str, name: &str, url: &str) -> Result<Option<String>, DomainError> {
        let name = Self::name("remote", name)?;
        let url = url.trim();
        if url.is_empty() || url.starts_with('-') {
            return Err(GitError::InvalidValue {
                field: "url",
                reason: "must be the address of a repository".into(),
            }
            .into());
        }
        self.deps
            .add
            .execute(CreateRemoteInput {
                dir,
                name: &name,
                url,
            })
            .await?;
        let scope = &FetchScope::Remote(name);
        let fetched = self.deps.fetch.execute(FetchRemoteInput { dir, scope }).await;
        Ok(fetched.err().map(|e| e.to_string()))
    }

    /// A name git cannot read as an option.
    fn name(field: &'static str, name: &str) -> Result<String, DomainError> {
        let reason = format!("\"{name}\" is not a valid name");
        let parsed = BranchName::parse(name).ok_or(GitError::InvalidValue { field, reason })?;
        Ok(parsed.into_string())
    }
}

#[cfg(test)]
#[path = "change_remote_use_case_tests.rs"]
mod tests;
