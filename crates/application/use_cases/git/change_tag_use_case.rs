use crate::request::{AnnounceChangesServiceRequest, ChangeTagUseCaseRequest, ResolveRepoDirServiceRequest};
use crate::response::ChangeTagUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    CreateTag, CreateTagInput, DeleteRemoteTag, DeleteRemoteTagInput, DeleteTag, DeleteTagInput, ListTags,
    PushTags,
};
use cyrano_domain::value_objects::{BranchName, TagAction};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ChangeTagUseCase`] needs.
pub struct ChangeTagUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub list: Arc<dyn ListTags>,
    pub create: Arc<dyn CreateTag>,
    pub delete: Arc<dyn DeleteTag>,
    pub delete_remote: Arc<dyn DeleteRemoteTag>,
    pub push: Arc<dyn PushTags>,
}

/// Creates, deletes and pushes tags.
pub struct ChangeTagUseCase {
    deps: ChangeTagUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ChangeTagUseCase {
    pub fn new(deps: ChangeTagUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ChangeTagUseCaseRequest,
    ) -> Result<ChangeTagUseCaseResponse, DomainError> {
        let ChangeTagUseCaseRequest { target, action } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        self.apply(&dir, action).await?;
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        let tags = self.deps.list.execute(&dir).await?;
        Ok(ChangeTagUseCaseResponse { tags })
    }
}

impl ChangeTagUseCase {
    async fn apply(&self, dir: &str, action: TagAction) -> Result<(), DomainError> {
        match action {
            TagAction::Create { name, message } => {
                let name = &Self::name("tag", &name)?;
                let message = message.as_deref().map(str::trim).filter(|text| !text.is_empty());
                self.deps
                    .create
                    .execute(CreateTagInput { dir, name, message })
                    .await?;
            }
            TagAction::Delete { name } => {
                let name = &Self::name("tag", &name)?;
                self.deps.delete.execute(DeleteTagInput { dir, name }).await?;
            }
            TagAction::DeleteRemote { remote, name } => {
                let (remote, name) = (&Self::name("remote", &remote)?, &Self::name("tag", &name)?);
                self.deps
                    .delete_remote
                    .execute(DeleteRemoteTagInput { dir, remote, name })
                    .await?;
            }
            TagAction::Push => self.deps.push.execute(dir).await?,
        }
        Ok(())
    }

    /// A name git cannot read as an option.
    fn name(field: &'static str, name: &str) -> Result<String, DomainError> {
        let reason = format!("\"{name}\" is not a valid name");
        let parsed = BranchName::parse(name).ok_or(GitError::InvalidValue { field, reason })?;
        Ok(parsed.into_string())
    }
}

#[cfg(test)]
#[path = "change_tag_use_case_tests.rs"]
mod tests;
