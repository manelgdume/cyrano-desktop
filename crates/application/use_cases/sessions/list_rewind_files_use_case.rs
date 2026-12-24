use crate::request::{
    GetProjectServiceRequest, GetSessionServiceRequest, ListRewindFilesServiceRequest,
    ListRewindFilesUseCaseRequest,
};
use crate::response::ListRewindFilesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, GetSessionService, ListRewindFilesService};
use cyrano_domain::entities::Message;
use cyrano_domain::repositories::MessageRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListRewindFilesUseCase`] needs.
pub struct ListRewindFilesUseCaseDeps {
    pub get_session: Arc<GetSessionService>,
    pub get_project: Arc<GetProjectService>,
    pub messages: Arc<dyn MessageRepository>,
    pub list_files: Arc<ListRewindFilesService>,
}

/// What rewinding to a prompt would do to the files, to tell the user before doing it.
pub struct ListRewindFilesUseCase {
    deps: ListRewindFilesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListRewindFilesUseCase {
    pub fn new(deps: ListRewindFilesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListRewindFilesUseCaseRequest,
    ) -> Result<ListRewindFilesUseCaseResponse, DomainError> {
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest {
                id: request.session_id,
            })
            .await?
            .session;
        let history = self.deps.messages.list_by_session(session.id).await?;
        let index = Message::find_prompt(&history, request.message_id)?;
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: session.project_id,
            })
            .await?
            .project;
        let files = self
            .deps
            .list_files
            .execute(ListRewindFilesServiceRequest {
                session: &session,
                project: &project,
                dropped: &history[index..],
            })
            .await?;
        Ok(ListRewindFilesUseCaseResponse {
            restored: files.restored,
            edited_by_others: files.edited_by_others,
        })
    }
}

#[cfg(test)]
#[path = "list_rewind_files_use_case_tests.rs"]
mod tests;
