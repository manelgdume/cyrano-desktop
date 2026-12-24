use cyrano_domain::entities::Attachment;

/// What [`StoreAttachmentsService`](crate::services::StoreAttachmentsService) gives back.
pub struct StoreAttachmentsServiceResponse {
    pub attachments: Vec<Attachment>,
}
