use crate::exceptions::WorkspaceResult;
use crate::value_objects::AttachmentFormat;

/// The text of a Word, Excel or PowerPoint file, which models don't open themselves.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ExtractDocumentText: Send + Sync {
    fn execute<'a>(&self, input: ExtractDocumentTextInput<'a>) -> WorkspaceResult<String>;
}

pub struct ExtractDocumentTextInput<'a> {
    pub format: AttachmentFormat,
    pub data: &'a [u8],
}
