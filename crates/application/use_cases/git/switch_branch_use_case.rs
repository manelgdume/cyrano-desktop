use crate::request::{
    AnnounceChangesServiceRequest, GitTarget, ResolveRepoDirServiceRequest, SwitchBranchUseCaseRequest,
};
use crate::response::SwitchBranchUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{
    CreateBranch, CreateBranchInput, GetRepoStatus, ListBranches, SwitchBranch, SwitchBranchInput,
};
use cyrano_domain::value_objects::BranchName;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`SwitchBranchUseCase`] needs.
pub struct SwitchBranchUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_status: Arc<dyn GetRepoStatus>,
    pub list_branches: Arc<dyn ListBranches>,
    pub switch: Arc<dyn SwitchBranch>,
    pub create: Arc<dyn CreateBranch>,
}

/// Checks out a branch in the project folder, or creates one there. An agent's worktree stays
/// on the branch the agent works on.
pub struct SwitchBranchUseCase {
    deps: SwitchBranchUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SwitchBranchUseCase {
    pub fn new(deps: SwitchBranchUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: SwitchBranchUseCaseRequest,
    ) -> Result<SwitchBranchUseCaseResponse, DomainError> {
        let SwitchBranchUseCaseRequest {
            project_id,
            branch,
            create,
            start,
        } = request;
        let target = GitTarget {
            project_id,
            session_id: None,
        };
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        if create {
            self.create_new(&dir, &branch, start.as_deref()).await?;
        } else {
            self.switch_to(&dir, &branch).await?;
        }
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target });
        let status = self.deps.get_status.execute(&dir).await?;
        Ok(SwitchBranchUseCaseResponse { status })
    }
}

impl SwitchBranchUseCase {
    async fn create_new(&self, dir: &str, name: &str, start: Option<&str>) -> Result<(), DomainError> {
        let name = Self::valid(name)?;
        let start = start.map(Self::valid).transpose()?;
        self.deps
            .create
            .execute(CreateBranchInput {
                dir,
                branch: name.as_str(),
                track: None,
                start: start.as_ref().map(BranchName::as_str),
            })
            .await?;
        Ok(())
    }

    fn valid(name: &str) -> Result<BranchName, DomainError> {
        BranchName::parse(name).ok_or_else(|| Self::invalid(format!("\"{name}\" is not a valid name")))
    }

    /// A remote branch is worked on through its local one, made the first time.
    async fn switch_to(&self, dir: &str, name: &str) -> Result<(), DomainError> {
        let branches = self.deps.list_branches.execute(dir).await?;
        let found = branches
            .iter()
            .find(|branch| branch.name == name)
            .ok_or_else(|| Self::invalid(format!("there is no branch \"{name}\"")))?;
        let local = match name.split_once('/') {
            Some((_, local)) if found.remote => local,
            _ => name,
        };
        if branches
            .iter()
            .any(|branch| !branch.remote && branch.name == local)
        {
            self.deps
                .switch
                .execute(SwitchBranchInput { dir, branch: local })
                .await?;
        } else {
            self.deps
                .create
                .execute(CreateBranchInput {
                    dir,
                    branch: local,
                    track: Some(name),
                    start: None,
                })
                .await?;
        }
        Ok(())
    }

    fn invalid(reason: String) -> DomainError {
        GitError::InvalidValue {
            field: "branch",
            reason,
        }
        .into()
    }
}

#[cfg(test)]
#[path = "switch_branch_use_case_tests.rs"]
mod tests;
