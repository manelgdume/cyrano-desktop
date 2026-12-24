use crate::request::ListRepoWorktreesServiceRequest;
use crate::response::{ListRepoWorktreesServiceResponse, RepoWorktree};
use cyrano_domain::entities::{Session, Worktree};
use cyrano_domain::ports::ListWorktrees;
use cyrano_domain::repositories::SessionRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListRepoWorktreesService`] needs.
pub struct ListRepoWorktreesServiceDeps {
    pub list: Arc<dyn ListWorktrees>,
    pub sessions: Arc<dyn SessionRepository>,
}

/// The worktrees of a repository, knowing which ones an agent works in.
pub struct ListRepoWorktreesService {
    deps: ListRepoWorktreesServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListRepoWorktreesService {
    pub fn new(deps: ListRepoWorktreesServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ListRepoWorktreesServiceRequest<'a>,
    ) -> Result<ListRepoWorktreesServiceResponse, DomainError> {
        let ListRepoWorktreesServiceRequest { dir } = request;
        let mut sessions = self.deps.sessions.list_active().await?;
        // An archived session can be opened again: its worktree is still its own.
        sessions.extend(self.deps.sessions.list_archived().await?);
        let worktrees = self
            .deps
            .list
            .execute(dir)
            .await?
            .into_iter()
            .map(|worktree| RepoWorktree {
                session_id: sessions
                    .iter()
                    .find(|session| Self::works_in(session, &worktree))
                    .map(|session| session.id),
                worktree,
            })
            .collect();
        Ok(ListRepoWorktreesServiceResponse { worktrees })
    }
}

impl ListRepoWorktreesService {
    fn works_in(session: &Session, worktree: &Worktree) -> bool {
        let path = session.worktree_path.as_deref();
        path.is_some_and(|path| worktree.is_at(path))
    }
}

#[cfg(test)]
#[path = "list_repo_worktrees_service_tests.rs"]
mod tests;
