use super::*;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn office(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, xml) in parts {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn text(format: AttachmentFormat, parts: &[(&str, &str)]) -> String {
    OfficeTextsAdapter::new()
        .execute(ExtractDocumentTextInput {
            format,
            data: &office(parts),
        })
        .unwrap()
}

#[test]
fn word_paragraphs_and_tables() {
    let xml = r#"<w:document xmlns:w="w"><w:body>
        <w:p><w:r><w:t>Terms &amp; </w:t></w:r><w:r><w:t>año</w:t></w:r></w:p>
        <w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
    </w:body></w:document>"#;

    let content = text(AttachmentFormat::Word, &[("word/document.xml", xml)]);
    assert_eq!(content, "Terms & año\nA\tB\t\n");
}

#[test]
fn slides_in_order() {
    let slide = |text: &str| format!(r#"<p:sld xmlns:a="a"><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:sld>"#);
    let (ten, two) = (slide("Ten"), slide("Two"));
    let content = text(
        AttachmentFormat::PowerPoint,
        &[("ppt/slides/slide10.xml", &ten), ("ppt/slides/slide2.xml", &two)],
    );
    assert_eq!(content, "## Slide 1\nTwo\n\n## Slide 2\nTen\n\n");
}

#[test]
fn sheets_with_shared_strings_and_gaps() {
    let content = text(
        AttachmentFormat::Excel,
        &[
            (
                "xl/workbook.xml",
                r#"<workbook><sheets><sheet name="Costs" sheetId="1"/></sheets></workbook>"#,
            ),
            (
                "xl/sharedStrings.xml",
                "<sst><si><t>Item</t></si><si><r><t>To</t></r><r><t>tal</t></r></si></sst>",
            ),
            (
                "xl/worksheets/sheet1.xml",
                r#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="s"><v>1</v></c></row><row r="2"><c r="A2" t="inlineStr"><is><t>Rent</t></is></c><c r="C2"><v>12.5</v></c></row></sheetData></worksheet>"#,
            ),
        ],
    );
    assert_eq!(content, "## Costs\nItem\t\tTotal\nRent\t\t12.5\n\n");
}

#[test]
fn a_damaged_file_is_an_error() {
    let input = ExtractDocumentTextInput {
        format: AttachmentFormat::Word,
        data: b"PK\x03\x04nope",
    };

    let error = OfficeTextsAdapter::new().execute(input).unwrap_err();

    assert!(
        matches!(&error, WorkspaceError::Io(reason) if reason.contains("Zip archive")),
        "{error}"
    );
}
