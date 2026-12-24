use crate::value_objects::AttachmentFormat;

/// What [`DetectAttachmentFormatService`](crate::services::DetectAttachmentFormatService) gives back.
pub struct DetectAttachmentFormatServiceResponse {
    /// `None` when it is not a file a prompt takes.
    pub format: Option<AttachmentFormat>,
}
