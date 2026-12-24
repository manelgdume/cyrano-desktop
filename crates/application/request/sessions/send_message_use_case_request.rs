use cyrano_domain::entities::{NewAttachment, SessionId};

#[derive(Debug, Clone)]
pub struct SendMessageUseCaseRequest {
    pub session_id: SessionId,
    /// May be empty when there are files.
    pub text: String,
    pub attachments: Vec<NewAttachment>,
}
