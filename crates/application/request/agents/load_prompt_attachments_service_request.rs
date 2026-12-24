use cyrano_domain::entities::Message;
use cyrano_domain::value_objects::ModelRef;

/// What [`LoadPromptAttachmentsService`](crate::services::LoadPromptAttachmentsService) takes.
pub struct LoadPromptAttachmentsServiceRequest<'a> {
    pub history: &'a [Message],
    pub model: &'a ModelRef,
}
