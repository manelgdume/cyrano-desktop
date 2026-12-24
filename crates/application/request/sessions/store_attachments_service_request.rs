use cyrano_domain::entities::{NewAttachment, SessionId};

/// What [`StoreAttachmentsService`](crate::services::StoreAttachmentsService) takes.
pub struct StoreAttachmentsServiceRequest {
    pub session_id: SessionId,
    pub files: Vec<NewAttachment>,
}
