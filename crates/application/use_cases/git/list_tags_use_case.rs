use crate::request::{ListTagsUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::ListTagsUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::entities::Tag;
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{IsRepository, ListRemoteTags, ListRemoteTagsInput, ListTags};
use cyrano_domain::value_objects::BranchName;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListTagsUseCase`] needs.
pub struct ListTagsUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub list: Arc<dyn ListTags>,
    pub list_remote: Arc<dyn ListRemoteTags>,
}

/// The tags of a repository, or of one of its remotes.
pub struct ListTagsUseCase {
    deps: ListTagsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListTagsUseCase {
    pub fn new(deps: ListTagsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListTagsUseCaseRequest,
    ) -> Result<ListTagsUseCaseResponse, DomainError> {
        let ListTagsUseCaseRequest { target, remote } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?
            .dir;
        let tags = match remote {
            _ if !self.deps.is_repository.execute(&dir).await? => Vec::new(),
            Some(remote) => self.remote_tags(&dir, &remote).await?,
            None => self.deps.list.execute(&dir).await?,
        };
        Ok(ListTagsUseCaseResponse { tags })
    }
}

impl ListTagsUseCase {
    async fn remote_tags(&self, dir: &str, remote: &str) -> Result<Vec<Tag>, DomainError> {
        let remote = &Self::name("remote", remote)?;
        let names = self
            .deps
            .list_remote
            .execute(ListRemoteTagsInput { dir, remote })
            .await?;
        Ok(names
            .into_iter()
            .map(|name| Tag {
                name,
                summary: String::new(),
            })
            .collect())
    }

    /// A name git cannot read as an option.
    fn name(field: &'static str, name: &str) -> Result<String, DomainError> {
        let reason = format!("\"{name}\" is not a valid name");
        let parsed = BranchName::parse(name).ok_or(GitError::InvalidValue { field, reason })?;
        Ok(parsed.into_string())
    }
}

#[cfg(test)]
#[path = "list_tags_use_case_tests.rs"]
mod tests;
