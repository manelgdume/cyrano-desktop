/// What [`DetectAttachmentFormatService`](crate::services::DetectAttachmentFormatService) takes.
pub struct DetectAttachmentFormatServiceRequest<'a> {
    pub name: &'a str,
    pub data: &'a [u8],
}
