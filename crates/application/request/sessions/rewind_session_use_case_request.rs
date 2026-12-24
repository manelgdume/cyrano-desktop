use cyrano_domain::entities::{MessageId, SessionId};

/// What [`RewindSessionUseCase`](crate::use_cases::sessions::RewindSessionUseCase) takes.
#[derive(Debug, Clone)]
pub struct RewindSessionUseCaseRequest {
    pub session_id: SessionId,
    /// The prompt to go back to: it and everything after it are dropped.
    pub message_id: MessageId,
}
