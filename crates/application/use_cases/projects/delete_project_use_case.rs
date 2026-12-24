use crate::request::{
    DeleteProjectUseCaseRequest, GetProjectServiceRequest, PurgeSessionServiceRequest,
    StopAgentsServiceRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, PurgeSessionService, StopAgentsService};
use cyrano_domain::entities::{ProjectId, Session};
use cyrano_domain::ports::KillShell;
use cyrano_domain::repositories::{ProjectRepository, SessionRepository, TerminalRepository};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`DeleteProjectUseCase`] needs.
pub struct DeleteProjectUseCaseDeps {
    pub get_project: Arc<GetProjectService>,
    pub projects: Arc<dyn ProjectRepository>,
    pub sessions: Arc<dyn SessionRepository>,
    pub terminals: Arc<dyn TerminalRepository>,
    pub stop_agents: Arc<StopAgentsService>,
    pub purge: Arc<PurgeSessionService>,
    pub kill_shell: Arc<dyn KillShell>,
}

/// Removes a project from Cyrano with all its sessions: their history, worktrees
/// (uncommitted work included) and terminals. The folder on disk, its branches and commits
/// are not touched. Agents that are working are stopped first.
pub struct DeleteProjectUseCase {
    deps: DeleteProjectUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl DeleteProjectUseCase {
    pub fn new(deps: DeleteProjectUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: DeleteProjectUseCaseRequest) -> Result<(), DomainError> {
        let DeleteProjectUseCaseRequest { id } = request;
        self.deps
            .get_project
            .execute(GetProjectServiceRequest { id })
            .await?;
        let working = self.list_active(id).await?;
        self.deps
            .stop_agents
            .execute(StopAgentsServiceRequest {
                session_ids: working.iter().map(|session| session.id).collect(),
            })
            .await?;
        // Read again once they have stopped: until then the agents can change them.
        let mut sessions = self.list_active(id).await?;
        // Archived ones too: a worktree kept for uncommitted work and checkpoints are theirs.
        sessions.extend(Self::of_project(id, self.deps.sessions.list_archived().await?));
        for session in &sessions {
            self.deps
                .purge
                .execute(PurgeSessionServiceRequest { session })
                .await?;
        }
        for terminal in self.deps.terminals.list_by_project(id).await? {
            self.deps
                .kill_shell
                .execute(terminal.id)
                .or_log("close the shell of a terminal");
        }
        self.deps.projects.delete(id).await.map_err(DomainError::from)
    }
}

impl DeleteProjectUseCase {
    async fn list_active(&self, id: ProjectId) -> Result<Vec<Session>, DomainError> {
        Ok(Self::of_project(id, self.deps.sessions.list_active().await?))
    }

    fn of_project(id: ProjectId, mut sessions: Vec<Session>) -> Vec<Session> {
        sessions.retain(|session| session.project_id == id);
        sessions
    }
}

#[cfg(test)]
#[path = "delete_project_use_case_tests.rs"]
mod tests;
