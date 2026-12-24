use crate::value_objects::AttachmentKind;
use serde::{Deserialize, Serialize};

/// The file formats a prompt takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentFormat {
    Png,
    Jpeg,
    Gif,
    Webp,
    Pdf,
    Word,
    Excel,
    PowerPoint,
    /// Plain text of any sort: notes, code, CSV, JSON…
    Text,
    Mp4,
    Mov,
    Webm,
    Avi,
    Mpeg,
}

impl AttachmentFormat {
    pub fn kind(self) -> AttachmentKind {
        match self {
            Self::Png | Self::Jpeg | Self::Gif | Self::Webp => AttachmentKind::Image,
            Self::Pdf | Self::Word | Self::Excel | Self::PowerPoint | Self::Text => AttachmentKind::Document,
            Self::Mp4 | Self::Mov | Self::Webm | Self::Avi | Self::Mpeg => AttachmentKind::Video,
        }
    }

    /// Zipped XML from Word, Excel or PowerPoint: models read its text, not the file.
    pub fn is_office(self) -> bool {
        matches!(self, Self::Word | Self::Excel | Self::PowerPoint)
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
            Self::Pdf => "application/pdf",
            Self::Word => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Excel => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::PowerPoint => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            Self::Text => "text/plain",
            Self::Mp4 => "video/mp4",
            Self::Mov => "video/quicktime",
            Self::Webm => "video/webm",
            Self::Avi => "video/avi",
            Self::Mpeg => "video/mpeg",
        }
    }

    /// The largest file taken, in megabytes. Images: Claude's 10 MB once in base64. Videos:
    /// what fits in one Gemini request (100 MB, base64 included).
    pub fn max_megabytes(self) -> u64 {
        match self.kind() {
            AttachmentKind::Image => 7,
            AttachmentKind::Document => 20,
            AttachmentKind::Video => 50,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn office_files_are_the_zipped_ones() {
        for format in [
            AttachmentFormat::Word,
            AttachmentFormat::Excel,
            AttachmentFormat::PowerPoint,
        ] {
            assert!(format.is_office(), "{format:?}");
        }
        assert!(!AttachmentFormat::Pdf.is_office());
        assert!(!AttachmentFormat::Text.is_office());
    }
}
