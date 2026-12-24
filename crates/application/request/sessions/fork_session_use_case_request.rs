use cyrano_domain::entities::{MessageId, SessionId};

/// What [`ForkSessionUseCase`](crate::use_cases::sessions::ForkSessionUseCase) takes.
#[derive(Debug, Clone)]
pub struct ForkSessionUseCaseRequest {
    pub session_id: SessionId,
    /// Fork from just before this prompt; `None` forks the whole session as it is now.
    pub message_id: Option<MessageId>,
}
