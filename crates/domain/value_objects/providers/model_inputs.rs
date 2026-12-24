use crate::value_objects::AttachmentFormat;
use serde::{Deserialize, Serialize};

/// The files a model takes as they are. Text and Office documents reach every model, as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ModelInputs {
    pub images: bool,
    pub pdfs: bool,
    pub videos: bool,
}

impl ModelInputs {
    pub fn takes(self, format: AttachmentFormat) -> bool {
        match format {
            AttachmentFormat::Png
            | AttachmentFormat::Jpeg
            | AttachmentFormat::Gif
            | AttachmentFormat::Webp => self.images,
            AttachmentFormat::Pdf => self.pdfs,
            AttachmentFormat::Word
            | AttachmentFormat::Excel
            | AttachmentFormat::PowerPoint
            | AttachmentFormat::Text => true,
            AttachmentFormat::Mp4
            | AttachmentFormat::Mov
            | AttachmentFormat::Webm
            | AttachmentFormat::Avi
            | AttachmentFormat::Mpeg => self.videos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: ModelInputs = ModelInputs {
        images: false,
        pdfs: false,
        videos: false,
    };

    /// Pictures, the PDF, what is sent as text and videos, in that order.
    const FORMATS: [AttachmentFormat; 14] = [
        AttachmentFormat::Png,
        AttachmentFormat::Jpeg,
        AttachmentFormat::Gif,
        AttachmentFormat::Webp,
        AttachmentFormat::Pdf,
        AttachmentFormat::Word,
        AttachmentFormat::Excel,
        AttachmentFormat::PowerPoint,
        AttachmentFormat::Text,
        AttachmentFormat::Mp4,
        AttachmentFormat::Mov,
        AttachmentFormat::Webm,
        AttachmentFormat::Avi,
        AttachmentFormat::Mpeg,
    ];

    #[test]
    fn text_and_office_reach_every_model_and_the_rest_only_those_that_take_it() {
        let as_text = &FORMATS[5..9];
        for (case, inputs, own) in [
            ("nothing", NOTHING, &FORMATS[..0]),
            (
                "images",
                ModelInputs {
                    images: true,
                    ..NOTHING
                },
                &FORMATS[..4],
            ),
            (
                "pdfs",
                ModelInputs {
                    pdfs: true,
                    ..NOTHING
                },
                &FORMATS[4..5],
            ),
            (
                "videos",
                ModelInputs {
                    videos: true,
                    ..NOTHING
                },
                &FORMATS[9..],
            ),
        ] {
            for format in FORMATS {
                let expected = own.contains(&format) || as_text.contains(&format);
                assert_eq!(inputs.takes(format), expected, "{case}: {format:?}");
            }
        }
    }
}
