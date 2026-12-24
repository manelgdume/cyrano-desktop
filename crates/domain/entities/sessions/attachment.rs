use crate::entities::AttachmentId;
use crate::value_objects::{AttachmentFormat, AttachmentKind};
use serde::{Deserialize, Serialize};

/// A file the user added to a prompt. Its contents are kept apart, by session and id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: AttachmentId,
    /// File name, as the user had it.
    pub name: String,
    pub format: AttachmentFormat,
    /// In bytes.
    pub size: u64,
}

impl Attachment {
    /// Names the file in the conversation, next to its contents.
    pub fn label(&self) -> String {
        format!("[Attached {}: {}]", self.noun(), self.name)
    }

    /// Stands in for contents the model does not take or that are gone.
    pub fn omission(&self) -> String {
        format!(
            "[Attached {}: {}. Its contents are not available to you: say so if they matter.]",
            self.noun(),
            self.name
        )
    }

    fn noun(&self) -> &'static str {
        match self.format.kind() {
            AttachmentKind::Image => "image",
            AttachmentKind::Document => "document",
            AttachmentKind::Video => "video",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn file(format: AttachmentFormat) -> Attachment {
        Attachment {
            id: AttachmentId(Uuid::nil()),
            name: "a file".into(),
            format,
            size: 1,
        }
    }

    #[test]
    fn the_model_is_told_what_was_attached_even_when_it_can_not_see_it() {
        for (format, noun) in [
            (AttachmentFormat::Webp, "image"),
            (AttachmentFormat::Excel, "document"),
            (AttachmentFormat::Mov, "video"),
        ] {
            let file = file(format);
            assert_eq!(file.label(), format!("[Attached {noun}: a file]"));
            assert!(
                file.omission()
                    .starts_with(&format!("[Attached {noun}: a file. ")),
                "{noun}"
            );
            assert!(file.omission().contains("not available to you"), "{noun}");
        }
    }
}
