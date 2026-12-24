use super::office_archive::OfficeArchive;
use super::office_sheets::OfficeSheets;
use super::office_xml::OfficeXml;
use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use cyrano_domain::ports::{ExtractDocumentText, ExtractDocumentTextInput};
use cyrano_domain::value_objects::AttachmentFormat;

/// The text of Word, PowerPoint and Excel files.
#[derive(Default)]
pub struct OfficeTextsAdapter;

impl OfficeTextsAdapter {
    pub fn new() -> Self {
        Self
    }

    fn slides(archive: &mut OfficeArchive<'_>) -> WorkspaceResult<String> {
        let mut text = String::new();
        for (index, name) in archive.numbered_parts("ppt/slides/slide").iter().enumerate() {
            let slide = OfficeXml::paragraphs(&archive.part(name)?)?;
            text.push_str(&format!("## Slide {}\n{}\n\n", index + 1, slide.trim()));
        }
        Ok(text)
    }

    /// Each sheet as rows of tab-separated cells.
    fn sheets(archive: &mut OfficeArchive<'_>) -> WorkspaceResult<String> {
        let shared = match archive.part("xl/sharedStrings.xml") {
            Ok(xml) => OfficeSheets::shared_strings(&xml)?,
            // A workbook without text has none.
            Err(_) => Vec::new(),
        };
        let names = OfficeSheets::sheet_names(&archive.part("xl/workbook.xml")?)?;
        let mut text = String::new();
        for (index, part) in archive.numbered_parts("xl/worksheets/sheet").iter().enumerate() {
            let rows = OfficeSheets::rows(&archive.part(part)?, &shared)?;
            let name = names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("Sheet {}", index + 1));
            text.push_str(&format!("## {name}\n{rows}\n"));
        }
        Ok(text)
    }
}

impl ExtractDocumentText for OfficeTextsAdapter {
    fn execute<'a>(&self, input: ExtractDocumentTextInput<'a>) -> WorkspaceResult<String> {
        let mut archive = OfficeArchive::open(input.data)?;
        match input.format {
            AttachmentFormat::Word => OfficeXml::paragraphs(&archive.part("word/document.xml")?),
            AttachmentFormat::PowerPoint => Self::slides(&mut archive),
            AttachmentFormat::Excel => Self::sheets(&mut archive),
            _ => Err(WorkspaceError::io("not an Office document")),
        }
    }
}

#[cfg(test)]
#[path = "office_texts_adapter_tests.rs"]
mod tests;
