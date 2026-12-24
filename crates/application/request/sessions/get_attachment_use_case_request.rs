use cyrano_domain::entities::{AttachmentId, SessionId};

/// What [`GetAttachmentUseCase`](crate::use_cases::sessions::GetAttachmentUseCase) takes.
pub struct GetAttachmentUseCaseRequest {
    pub session_id: SessionId,
    pub attachment_id: AttachmentId,
}
