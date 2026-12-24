use crate::request::DetectAttachmentFormatServiceRequest;
use crate::response::DetectAttachmentFormatServiceResponse;
use crate::value_objects::AttachmentFormat;

/// Tells what an attached file is from its contents: names and the types browsers give lie
/// (`.ts` is a video to them). Only the Office formats, zip files all, need the extension.
#[derive(Debug, Default, Clone, Copy)]
pub struct DetectAttachmentFormatService;

impl DetectAttachmentFormatService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        request: DetectAttachmentFormatServiceRequest<'_>,
    ) -> DetectAttachmentFormatServiceResponse {
        let DetectAttachmentFormatServiceRequest { name, data } = request;
        let format = match data {
            [0x89, b'P', b'N', b'G', ..] => Some(AttachmentFormat::Png),
            [0xFF, 0xD8, 0xFF, ..] => Some(AttachmentFormat::Jpeg),
            [b'G', b'I', b'F', b'8', ..] => Some(AttachmentFormat::Gif),
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(AttachmentFormat::Webp),
            [b'R', b'I', b'F', b'F', _, _, _, _, b'A', b'V', b'I', b' ', ..] => Some(AttachmentFormat::Avi),
            [b'%', b'P', b'D', b'F', ..] => Some(AttachmentFormat::Pdf),
            [b'P', b'K', 3, 4, ..] => Self::office(name),
            [0x1A, 0x45, 0xDF, 0xA3, ..] => Some(AttachmentFormat::Webm),
            [0, 0, 1, 0xB3 | 0xBA, ..] => Some(AttachmentFormat::Mpeg),
            [_, _, _, _, b'f', b't', b'y', b'p', first, second, third, fourth, ..] => {
                Self::iso_media(&[*first, *second, *third, *fourth])
            }
            _ => Self::is_text(data).then_some(AttachmentFormat::Text),
        };
        DetectAttachmentFormatServiceResponse { format }
    }

    fn office(name: &str) -> Option<AttachmentFormat> {
        let (_, extension) = name.rsplit_once('.')?;
        match extension.to_ascii_lowercase().as_str() {
            "docx" => Some(AttachmentFormat::Word),
            "xlsx" => Some(AttachmentFormat::Excel),
            "pptx" => Some(AttachmentFormat::PowerPoint),
            _ => None,
        }
    }

    /// The container MP4 shares with QuickTime, and with audio and HEIC/AVIF pictures.
    fn iso_media(brand: &[u8; 4]) -> Option<AttachmentFormat> {
        match brand {
            b"qt  " => Some(AttachmentFormat::Mov),
            b"heic" | b"heix" | b"hevc" | b"mif1" | b"msf1" | b"avif" | b"avis" | b"M4A " | b"M4B " => None,
            _ => Some(AttachmentFormat::Mp4),
        }
    }

    /// No control characters but the ones text uses.
    fn is_text(data: &[u8]) -> bool {
        !data.is_empty()
            && data
                .iter()
                .all(|byte| *byte >= 0x20 || matches!(byte, b'\t' | b'\n' | b'\r' | 0x0C | 0x1B))
    }
}

#[cfg(test)]
#[path = "detect_attachment_format_service_tests.rs"]
mod tests;
