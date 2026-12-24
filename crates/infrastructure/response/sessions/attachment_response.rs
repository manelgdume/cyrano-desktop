use crate::response::{n32, AttachmentKindResponse};
use cyrano_domain::entities::Attachment;
use serde::Serialize;

/// A file sent in a prompt; its contents come from `getAttachmentCommand`.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentResponse {
    pub id: String,
    pub name: String,
    pub kind: AttachmentKindResponse,
    pub media_type: String,
    /// In bytes.
    pub size: u32,
}

impl From<Attachment> for AttachmentResponse {
    fn from(attachment: Attachment) -> Self {
        Self {
            id: attachment.id.to_string(),
            name: attachment.name,
            kind: attachment.format.kind().into(),
            media_type: attachment.format.media_type().into(),
            size: n32(attachment.size),
        }
    }
}
