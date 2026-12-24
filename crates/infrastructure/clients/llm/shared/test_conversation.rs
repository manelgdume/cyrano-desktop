use cyrano_domain::entities::{Attachment, AttachmentId, Message, MessageId, PromptAttachments, SessionId};
use cyrano_domain::value_objects::{AttachmentFormat, Block, PromptPart, ProviderState, Role};
use std::collections::HashMap;

/// The messages the clients' tests send.
pub(crate) struct TestConversation;

impl TestConversation {
    pub(crate) fn message(role: Role, blocks: Vec<Block>) -> Message {
        Message {
            id: MessageId(uuid::Uuid::nil()),
            session_id: SessionId(uuid::Uuid::nil()),
            role,
            blocks,
            model: None,
            usage: None,
            provider_state: None,
            created_at: time::OffsetDateTime::UNIX_EPOCH,
        }
    }

    /// A reply with what `provider` needs to get it back.
    pub(crate) fn reply_of(provider: &str, data: String, blocks: Vec<Block>) -> Message {
        Message {
            provider_state: Some(ProviderState {
                provider: provider.into(),
                data,
            }),
            ..Self::message(Role::Assistant, blocks)
        }
    }

    pub(crate) fn text(text: &str) -> Block {
        Block::Text { text: text.into() }
    }

    /// A prompt with a picture, a PDF and a video, and what they hold.
    pub(crate) fn prompt_with_files() -> (Message, PromptAttachments) {
        let mut blocks = Vec::new();
        let mut contents = HashMap::new();
        for (number, name, format) in [
            (1, "a.png", AttachmentFormat::Png),
            (2, "b.pdf", AttachmentFormat::Pdf),
            (3, "c.mp4", AttachmentFormat::Mp4),
        ] {
            let attachment = Attachment {
                id: AttachmentId(uuid::Uuid::from_u128(number)),
                name: name.into(),
                format,
                size: 3,
            };
            blocks.push(Block::Attachment {
                attachment: attachment.clone(),
            });
            let (id, data) = (attachment.id, vec![1, 2, 3]);
            let part = match format {
                AttachmentFormat::Png => PromptPart::Image { attachment, data },
                AttachmentFormat::Pdf => PromptPart::Pdf { attachment, data },
                _ => PromptPart::Video { attachment, data },
            };
            contents.insert(id, part);
        }
        blocks.push(Self::text("look"));
        (Self::message(Role::User, blocks), PromptAttachments(contents))
    }
}
