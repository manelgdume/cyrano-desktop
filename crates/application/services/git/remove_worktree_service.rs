use crate::request::RemoveWorktreeServiceRequest;
use cyrano_domain::ports::{DeleteWorktree, DeleteWorktreeInput};
use cyrano_domain::value_objects::AgentRole;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`RemoveWorktreeService`] needs.
pub struct RemoveWorktreeServiceDeps {
    pub delete_worktree: Arc<dyn DeleteWorktree>,
}

/// Removes a session's worktree (the branch stays, with its commits). Without `force`, git
/// refuses to remove a worktree with uncommitted work. The one a subagent works in is its parent's,
/// and stays.
pub struct RemoveWorktreeService {
    deps: RemoveWorktreeServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl RemoveWorktreeService {
    pub fn new(deps: RemoveWorktreeServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, input: RemoveWorktreeServiceRequest<'a>) -> Result<(), DomainError> {
        if input.session.role() == AgentRole::Subagent {
            return Ok(());
        }
        if let Some(path) = &input.session.worktree_path {
            self.deps
                .delete_worktree
                .execute(DeleteWorktreeInput {
                    repo: &input.project.root_path,
                    path,
                    force: input.force,
                })
                .await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "remove_worktree_service_tests.rs"]
mod tests;
