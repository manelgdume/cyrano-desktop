use crate::request::{
    GetSessionServiceRequest, SendMessageUseCaseRequest, StartAgentServiceRequest,
    StoreAttachmentsServiceRequest, UpdateSessionServiceRequest,
};
use crate::response::SendMessageUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetSessionService, StartAgentService, StoreAttachmentsService, UpdateSessionService};
use cyrano_domain::entities::{AgentRun, Attachment, Message, MessageId, Session, SessionId};
use cyrano_domain::exceptions::{AgentError, SessionError};
use cyrano_domain::ports::{CurrentTime, GenerateId};
use cyrano_domain::repositories::AgentRunRepository;
use cyrano_domain::request::BuildBranchNameServiceRequest;
use cyrano_domain::services::BuildBranchNameService;
use cyrano_domain::value_objects::{Block, Role, SessionChanges};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What sending a message talks to.
#[derive(Clone)]
pub struct SendMessageUseCaseDeps {
    pub get_session: Arc<GetSessionService>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub store_attachments: Arc<StoreAttachmentsService>,
    pub start_agent: Arc<StartAgentService>,
    pub update_session: Arc<UpdateSessionService>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Sends a prompt and starts (or queues) the agent.
pub struct SendMessageUseCase {
    deps: SendMessageUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SendMessageUseCase {
    pub fn new(deps: SendMessageUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: SendMessageUseCaseRequest,
    ) -> Result<SendMessageUseCaseResponse, DomainError> {
        let SendMessageUseCaseRequest {
            session_id,
            text,
            attachments,
        } = input;
        let text = text.trim();
        if attachments.is_empty() {
            Self::require_text(text)?;
        }
        // No files are kept for a session that does not exist.
        self.session(session_id).await?;
        let last_run = self.deps.runs.get_last(session_id).await?;
        if last_run.as_ref().is_some_and(AgentRun::is_active) {
            return Err(AgentError::Working.into());
        }
        let attachments = self
            .deps
            .store_attachments
            .execute(StoreAttachmentsServiceRequest {
                session_id,
                files: attachments,
            })
            .await?
            .attachments;
        // Read now: the user can have named it while its files were kept.
        let session = self.session(session_id).await?;
        if session.has_default_title() {
            // A prompt that is only files takes the name of the first.
            let name = attachments.first().map_or("", |file| file.name.as_str());
            let subject = if text.is_empty() { name } else { text };
            self.name_task_after(&session, subject).await?;
        }
        let message = self.prompt(session_id, text, attachments);
        self.deps
            .start_agent
            .execute(StartAgentServiceRequest {
                prompt: message.clone(),
                context_tokens: last_run.map_or(0, |run| run.context_tokens),
            })
            .await?;
        Ok(SendMessageUseCaseResponse { message })
    }
}

impl SendMessageUseCase {
    fn require_text(text: &str) -> Result<(), DomainError> {
        if text.is_empty() {
            return Err(SessionError::InvalidValue {
                field: "message",
                reason: "must not be empty".into(),
            }
            .into());
        }
        Ok(())
    }

    async fn session(&self, id: SessionId) -> Result<Session, DomainError> {
        self.deps
            .get_session
            .execute(GetSessionServiceRequest { id })
            .await
            .map(|response| response.session)
    }

    /// The first prompt names the task (and its branch, while no worktree exists yet).
    async fn name_task_after(&self, session: &Session, text: &str) -> Result<(), DomainError> {
        let title = Self::title_from(text);
        let branch = session
            .worktree_path
            .is_none()
            .then(|| Self::branch_for(session.id, &title));
        let changes = SessionChanges {
            title: Some(title),
            branch,
            ..SessionChanges::default()
        };
        self.deps
            .update_session
            .execute(UpdateSessionServiceRequest {
                session_id: session.id,
                changes,
            })
            .await?;
        Ok(())
    }

    /// The prompt's first line, up to 60 characters.
    fn title_from(text: &str) -> String {
        let title: String = text.lines().next().unwrap_or(text).chars().take(60).collect();
        title.trim().to_string()
    }

    /// A branch named after the title, with the end of the session id so it stays unique.
    fn branch_for(id: SessionId, title: &str) -> String {
        let simple = id.as_uuid().simple().to_string();
        let name = BuildBranchNameService::new()
            .execute(BuildBranchNameServiceRequest { title })
            .branch;
        format!("{name}-{}", &simple[simple.len() - 4..])
    }

    fn prompt(&self, session_id: SessionId, text: &str, attachments: Vec<Attachment>) -> Message {
        let mut blocks: Vec<Block> = attachments
            .into_iter()
            .map(|attachment| Block::Attachment { attachment })
            .collect();
        if !text.is_empty() {
            blocks.push(Block::Text { text: text.into() });
        }
        Message {
            id: MessageId(self.deps.ids.execute()),
            session_id,
            role: Role::User,
            blocks,
            model: None,
            usage: None,
            provider_state: None,
            created_at: self.deps.clock.execute(),
        }
    }
}

#[cfg(test)]
#[path = "send_message_use_case_tests.rs"]
mod tests;
