use crate::entities::{AttachmentId, Message};
use crate::value_objects::PromptPart;
use std::collections::HashMap;

/// The contents of a conversation's attachments, as the model of the request takes them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PromptAttachments(pub HashMap<AttachmentId, PromptPart>);

impl PromptAttachments {
    /// A user message in pieces: its files, each after its name, and then its text (models
    /// answer better with the text last). The pictures of tool results are among them: not every
    /// provider takes them inside the result.
    pub fn parts_of(&self, message: &Message) -> Vec<PromptPart> {
        let mut parts = Vec::new();
        for attachment in message.files() {
            match self.0.get(&attachment.id) {
                Some(PromptPart::Text(text)) => parts.push(PromptPart::Text(text.clone())),
                Some(part) => {
                    parts.push(PromptPart::Text(attachment.label()));
                    parts.push(part.clone());
                }
                None => parts.push(PromptPart::Text(attachment.omission())),
            }
        }
        let text = message.text();
        if !text.is_empty() {
            parts.push(PromptPart::Text(text));
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{Attachment, MessageId, SessionId};
    use crate::value_objects::{AttachmentFormat, Block, Role};
    use uuid::Uuid;

    #[test]
    fn files_go_first_with_their_name_and_missing_ones_leave_a_note() {
        let file = |number: u128, name: &str| Attachment {
            id: AttachmentId(Uuid::from_u128(number)),
            name: name.into(),
            format: AttachmentFormat::Png,
            size: 3,
        };
        let (shown, gone) = (file(1, "login.png"), file(2, "old.png"));
        let message = Message {
            id: MessageId(Uuid::nil()),
            session_id: SessionId(Uuid::nil()),
            role: Role::User,
            blocks: vec![
                Block::Text {
                    text: "what is wrong?".into(),
                },
                Block::Attachment {
                    attachment: shown.clone(),
                },
                Block::ToolResult {
                    tool_use_id: "call".into(),
                    content: "[Image old.png]".into(),
                    is_error: false,
                    attachments: vec![gone.clone()],
                },
            ],
            model: None,
            usage: None,
            provider_state: None,
            created_at: time::OffsetDateTime::UNIX_EPOCH,
        };
        let image = PromptPart::Image {
            attachment: shown.clone(),
            data: vec![1, 2, 3],
        };

        let parts = PromptAttachments(HashMap::from([(shown.id, image.clone())])).parts_of(&message);

        assert_eq!(
            parts,
            vec![
                PromptPart::Text("[Attached image: login.png]".into()),
                image,
                PromptPart::Text(gone.omission()),
                PromptPart::Text("what is wrong?".into()),
            ]
        );
    }
}
