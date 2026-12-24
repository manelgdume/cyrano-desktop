use crate::request::{GetProjectServiceRequest, GetSessionServiceRequest, ResolveGitDirServiceRequest};
use crate::response::ResolveGitDirServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, GetSessionService};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResolveGitDirService`] needs.
pub struct ResolveGitDirServiceDeps {
    pub get_project: Arc<GetProjectService>,
    pub get_session: Arc<GetSessionService>,
}

/// The directory git runs in for a target: the session's worktree, else the project root.
pub struct ResolveGitDirService {
    deps: ResolveGitDirServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ResolveGitDirService {
    pub fn new(deps: ResolveGitDirServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ResolveGitDirServiceRequest,
    ) -> Result<ResolveGitDirServiceResponse, DomainError> {
        let ResolveGitDirServiceRequest { target } = request;
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: target.project_id,
            })
            .await?
            .project;
        let Some(id) = target.session_id else {
            return Ok(ResolveGitDirServiceResponse {
                dir: project.root_path,
            });
        };
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id })
            .await?
            .session;
        Ok(ResolveGitDirServiceResponse {
            dir: session.workdir(&project).to_string(),
        })
    }
}

#[cfg(test)]
#[path = "resolve_git_dir_service_tests.rs"]
mod tests;
