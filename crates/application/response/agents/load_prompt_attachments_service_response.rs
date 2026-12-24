use cyrano_domain::entities::PromptAttachments;

/// What [`LoadPromptAttachmentsService`](crate::services::LoadPromptAttachmentsService) returns.
pub struct LoadPromptAttachmentsServiceResponse {
    pub attachments: PromptAttachments,
}
