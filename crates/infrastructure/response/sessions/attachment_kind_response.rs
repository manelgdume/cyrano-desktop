use cyrano_domain::value_objects::AttachmentKind;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentKindResponse {
    Image,
    Document,
    Video,
}

impl From<AttachmentKind> for AttachmentKindResponse {
    fn from(kind: AttachmentKind) -> Self {
        match kind {
            AttachmentKind::Image => Self::Image,
            AttachmentKind::Document => Self::Document,
            AttachmentKind::Video => Self::Video,
        }
    }
}
