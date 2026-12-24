use cyrano_domain::entities::{MessageId, SessionId};

/// What [`ListRewindFilesUseCase`](crate::use_cases::sessions::ListRewindFilesUseCase) takes.
#[derive(Debug, Clone)]
pub struct ListRewindFilesUseCaseRequest {
    pub session_id: SessionId,
    /// The prompt to go back to.
    pub message_id: MessageId,
}
