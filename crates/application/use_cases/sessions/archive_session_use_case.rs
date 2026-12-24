use crate::request::{
    ArchiveSessionUseCaseRequest, RemoveWorktreeServiceRequest, StopAgentsServiceRequest,
    UpdateSessionServiceRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{RemoveWorktreeService, StopAgentsService, UpdateSessionService};
use cyrano_domain::entities::Session;
use cyrano_domain::repositories::ProjectRepository;
use cyrano_domain::value_objects::{Change, SessionChanges};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`ArchiveSessionUseCase`] needs.
pub struct ArchiveSessionUseCaseDeps {
    pub stop_agents: Arc<StopAgentsService>,
    pub update_session: Arc<UpdateSessionService>,
    pub projects: Arc<dyn ProjectRepository>,
    pub remove_worktree: Arc<RemoveWorktreeService>,
}

/// Hides a session from the sidebar and removes its worktree. Its history and branch are kept.
/// If its agent is working, it is stopped first.
pub struct ArchiveSessionUseCase {
    deps: ArchiveSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ArchiveSessionUseCase {
    pub fn new(deps: ArchiveSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: ArchiveSessionUseCaseRequest) -> Result<(), DomainError> {
        let ArchiveSessionUseCaseRequest { id } = request;
        self.deps
            .stop_agents
            .execute(StopAgentsServiceRequest {
                session_ids: vec![id],
            })
            .await?;
        let changes = SessionChanges {
            archived: Some(true),
            ..SessionChanges::default()
        };
        let session = self
            .deps
            .update_session
            .execute(UpdateSessionServiceRequest {
                session_id: id,
                changes,
            })
            .await?
            .session;
        self.remove_worktree(session).await;
        Ok(())
    }
}

impl ArchiveSessionUseCase {
    /// Only once the session is archived: one that could not be is left as it was. Nothing here
    /// brings it back, so failures are not reported: git refuses to remove a worktree with
    /// uncommitted work, and one the session wrongly believes to have is made again if needed.
    async fn remove_worktree(&self, session: Session) {
        if session.worktree_path.is_none() {
            return;
        }
        let Ok(Some(project)) = self.deps.projects.get(session.project_id).await else {
            return;
        };
        let removed = self
            .deps
            .remove_worktree
            .execute(RemoveWorktreeServiceRequest {
                session: &session,
                project: &project,
                force: false,
            })
            .await;
        if removed.is_ok() {
            let request = UpdateSessionServiceRequest {
                session_id: session.id,
                changes: SessionChanges {
                    worktree_path: Change::Reset,
                    ..SessionChanges::default()
                },
            };
            self.deps
                .update_session
                .execute(request)
                .await
                .or_log("note that the worktree of a session is gone");
        }
    }
}

#[cfg(test)]
#[path = "archive_session_use_case_tests.rs"]
mod tests;
