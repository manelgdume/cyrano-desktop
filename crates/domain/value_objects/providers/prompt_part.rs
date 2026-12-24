use crate::entities::Attachment;

/// One piece of a user message, ready for a provider client to put in its own format.
#[derive(Debug, Clone, PartialEq)]
pub enum PromptPart {
    Text(String),
    Image { attachment: Attachment, data: Vec<u8> },
    Pdf { attachment: Attachment, data: Vec<u8> },
    Video { attachment: Attachment, data: Vec<u8> },
}
