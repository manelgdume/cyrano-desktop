use crate::request::{PurgeSessionServiceRequest, RemoveWorktreeServiceRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::RemoveWorktreeService;
use cyrano_domain::entities::{Project, ProjectId, Session};
use cyrano_domain::ports::{
    DeleteCheckpoints, DeleteCheckpointsInput, DeleteMergedBranch, DeleteMergedBranchInput, KillShell,
};
use cyrano_domain::repositories::{
    AttachmentRepository, ProjectRepository, SessionRepository, TerminalRepository,
};
use cyrano_domain::value_objects::CheckpointName;
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`PurgeSessionService`] needs.
pub struct PurgeSessionServiceDeps {
    pub sessions: Arc<dyn SessionRepository>,
    pub projects: Arc<dyn ProjectRepository>,
    pub attachments: Arc<dyn AttachmentRepository>,
    pub remove_worktree: Arc<RemoveWorktreeService>,
    pub terminals: Arc<dyn TerminalRepository>,
    pub kill_shell: Arc<dyn KillShell>,
    /// Drops the session's rewind checkpoints.
    pub delete_checkpoints: Arc<dyn DeleteCheckpoints>,
    /// Drops the agent's branch when it holds no work of its own.
    pub delete_branch: Arc<dyn DeleteMergedBranch>,
}

/// Deletes a session whose agent is not working: its history and the files in it, its worktree
/// (uncommitted work included) with the terminals in it, its branch when nothing on it is new,
/// and its rewind checkpoints.
pub struct PurgeSessionService {
    deps: PurgeSessionServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl PurgeSessionService {
    pub fn new(deps: PurgeSessionServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: PurgeSessionServiceRequest<'a>) -> Result<(), DomainError> {
        let PurgeSessionServiceRequest { session } = request;
        self.purge_work(session).await?;
        self.deps.attachments.delete_by_session(session.id).await?;
        self.deps
            .sessions
            .delete(session.id)
            .await
            .map_err(DomainError::from)
    }
}

impl PurgeSessionService {
    /// What the agent leaves outside the database: checkpoints, worktree, terminals and branch.
    /// Without its project only the terminals can go. The checkpoints go last: an agent whose
    /// worktree can't be removed is kept, and can still be rewound.
    async fn purge_work(&self, session: &Session) -> Result<(), DomainError> {
        let project = self.deps.projects.get(session.project_id).await?;
        if let Some(project) = &project {
            self.deps
                .remove_worktree
                .execute(RemoveWorktreeServiceRequest {
                    session,
                    project,
                    force: true,
                })
                .await?;
        }
        if let Some(path) = &session.worktree_path {
            self.delete_terminals_in(session.project_id, path).await?;
        }
        if let Some(project) = &project {
            // After the worktree: git keeps a branch that is checked out.
            self.delete_branch(session, project).await?;
            self.delete_checkpoints(session, project).await;
        }
        Ok(())
    }

    async fn delete_terminals_in(&self, project: ProjectId, worktree_path: &str) -> Result<(), DomainError> {
        for terminal in self.deps.terminals.list_by_project(project).await? {
            if terminal.cwd == worktree_path {
                self.deps
                    .kill_shell
                    .execute(terminal.id)
                    .or_log("close the shell of a terminal");
                self.deps.terminals.delete(terminal.id).await?;
            }
        }
        Ok(())
    }

    /// An agent branch (`agent/…`) no other session works on, if git finds nothing on it that
    /// is not in the checked-out branch already. Commits of its own keep it.
    async fn delete_branch(&self, session: &Session, project: &Project) -> Result<(), DomainError> {
        let Some(branch) = session.agent_branch() else {
            return Ok(());
        };
        let mut others = self.deps.sessions.list_active().await?;
        others.extend(self.deps.sessions.list_archived().await?);
        if others
            .iter()
            .any(|other| other.id != session.id && other.branch.as_deref() == Some(branch))
        {
            return Ok(());
        }
        // Git refuses when the branch has commits of its own.
        let _ = self
            .deps
            .delete_branch
            .execute(DeleteMergedBranchInput {
                repo: &project.root_path,
                branch,
            })
            .await;
        Ok(())
    }

    /// Checkpoints live in the project's repository; failing to drop them only keeps their files.
    async fn delete_checkpoints(&self, session: &Session, project: &Project) {
        let prefix = CheckpointName::session_prefix(session.id);
        self.deps
            .delete_checkpoints
            .execute(DeleteCheckpointsInput {
                dir: &project.root_path,
                prefix: &prefix,
            })
            .await
            .or_log("delete the checkpoints of a session");
    }
}

#[cfg(test)]
#[path = "purge_session_service_tests.rs"]
mod tests;
