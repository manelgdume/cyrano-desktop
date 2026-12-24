use crate::request::{
    GetProjectServiceRequest, GetSessionServiceRequest, ListRewindFilesServiceRequest,
    RewindSessionUseCaseRequest, StopAgentsServiceRequest, UpdateSessionServiceRequest,
};
use crate::response::RewindSessionUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{
    GetProjectService, GetSessionService, ListRewindFilesService, StopAgentsService, UpdateSessionService,
};
use cyrano_domain::entities::{Message, Project, Session};
use cyrano_domain::ports::{EmitEvent, RestoreCheckpointFiles, RestoreCheckpointFilesInput};
use cyrano_domain::repositories::{AttachmentRepository, MessageRepository};
use cyrano_domain::value_objects::{DomainEvent, SessionChanges};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`RewindSessionUseCase`] needs.
pub struct RewindSessionUseCaseDeps {
    pub stop_agents: Arc<StopAgentsService>,
    pub get_session: Arc<GetSessionService>,
    pub get_project: Arc<GetProjectService>,
    pub messages: Arc<dyn MessageRepository>,
    pub attachments: Arc<dyn AttachmentRepository>,
    pub list_files: Arc<ListRewindFilesService>,
    pub restore: Arc<dyn RestoreCheckpointFiles>,
    pub events: Arc<dyn EmitEvent>,
    pub update_session: Arc<UpdateSessionService>,
}

/// Goes back to just before one of the user's prompts: the files the agent changed since return
/// to how they were when it was sent, and the prompt and everything after it leave the
/// conversation. If the agent is working, it is stopped first.
pub struct RewindSessionUseCase {
    deps: RewindSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl RewindSessionUseCase {
    pub fn new(deps: RewindSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: RewindSessionUseCaseRequest,
    ) -> Result<RewindSessionUseCaseResponse, DomainError> {
        let RewindSessionUseCaseRequest {
            session_id,
            message_id,
        } = request;
        self.deps
            .stop_agents
            .execute(StopAgentsServiceRequest {
                session_ids: vec![session_id],
            })
            .await?;
        // Read once it has stopped: until then the agent can change it.
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id: session_id })
            .await?
            .session;
        let history = self.deps.messages.list_by_session(session_id).await?;
        let dropped = &history[Message::find_prompt(&history, message_id)?..];
        let prompt = &dropped[0];
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: session.project_id,
            })
            .await?
            .project;
        // Files first: if they can't be restored, the conversation stays as it is.
        let files_restored = self.restore_files(&session, &project, dropped).await?;
        self.forget(&session, prompt, dropped).await?;
        // Nothing of the session itself changes but when it was last used.
        let session = self
            .deps
            .update_session
            .execute(UpdateSessionServiceRequest {
                session_id,
                changes: SessionChanges::default(),
            })
            .await?
            .session;
        self.deps.events.execute(DomainEvent::ChangesUpdated {
            project_id: project.id,
            session_id: Some(session.id),
        });
        Ok(RewindSessionUseCaseResponse {
            session,
            prompt: prompt.text(),
            files_restored,
        })
    }
}

impl RewindSessionUseCase {
    /// What the agent did to the files since the first of the `dropped` messages is undone.
    /// `false` when nothing was saved to go back to.
    async fn restore_files(
        &self,
        session: &Session,
        project: &Project,
        dropped: &[Message],
    ) -> Result<bool, DomainError> {
        let files = self
            .deps
            .list_files
            .execute(ListRewindFilesServiceRequest {
                session,
                project,
                dropped,
            })
            .await?;
        let Some(checkpoint) = files.checkpoint else {
            return Ok(false);
        };
        self.deps
            .restore
            .execute(RestoreCheckpointFilesInput {
                dir: session.workdir(project),
                name: checkpoint.as_str(),
                paths: &files.restored,
            })
            .await?;
        Ok(true)
    }

    /// Takes the prompt and everything after it (`dropped`) out of the conversation; what the
    /// agent did for them goes with them. Their files go after, and one that stays goes with the
    /// session.
    async fn forget(
        &self,
        session: &Session,
        prompt: &Message,
        dropped: &[Message],
    ) -> Result<(), DomainError> {
        self.deps.messages.delete_from(session.id, prompt.id).await?;
        for attachment in dropped.iter().flat_map(Message::attachments) {
            self.deps
                .attachments
                .delete(session.id, attachment.id)
                .await
                .or_log("delete an attachment of a rewound prompt");
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "rewind_session_use_case_tests.rs"]
mod tests;
