use base64::prelude::{Engine, BASE64_STANDARD};
use cyrano_domain::entities::Attachment;

/// A file as JSON APIs take it.
pub(crate) struct EncodedFile;

impl EncodedFile {
    pub(crate) fn base64(data: &[u8]) -> String {
        BASE64_STANDARD.encode(data)
    }

    /// `data:image/png;base64,…`
    pub(crate) fn data_url(attachment: &Attachment, data: &[u8]) -> String {
        format!(
            "data:{};base64,{}",
            attachment.format.media_type(),
            Self::base64(data)
        )
    }
}

#[cfg(test)]
#[path = "encoded_file_tests.rs"]
mod tests;
