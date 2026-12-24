use super::*;

fn detect(name: &str, data: &[u8]) -> Option<AttachmentFormat> {
    DetectAttachmentFormatService::new()
        .execute(DetectAttachmentFormatServiceRequest { name, data })
        .format
}

#[test]
fn contents_decide_and_not_the_name() {
    for (name, data, expected) in [
        ("a.txt", &b"\x89PNG\r\n\x1a\n"[..], AttachmentFormat::Png),
        ("a", b"\xff\xd8\xff\xe0", AttachmentFormat::Jpeg),
        ("a", b"GIF89a", AttachmentFormat::Gif),
        ("a", b"RIFF\0\0\0\0WEBPVP8 ", AttachmentFormat::Webp),
        ("a", b"%PDF-1.7", AttachmentFormat::Pdf),
        ("a", b"\0\0\0\x18ftypisom", AttachmentFormat::Mp4),
        ("a", b"\0\0\0\x18ftypqt  ", AttachmentFormat::Mov),
        ("a", b"RIFF\0\0\0\0AVI LIST", AttachmentFormat::Avi),
        ("a", b"\x1a\x45\xdf\xa3", AttachmentFormat::Webm),
        ("a", b"\0\0\x01\xba", AttachmentFormat::Mpeg),
        ("main.ts", b"export const a = 1;\n", AttachmentFormat::Text),
        ("a.csv", b"a\xf1o;total\n", AttachmentFormat::Text),
    ] {
        let format = detect(name, data);

        assert_eq!(format, Some(expected), "{name}: {expected:?}");
    }
}

#[test]
fn office_files_go_by_extension() {
    for (name, expected) in [
        ("Plan.DOCX", Some(AttachmentFormat::Word)),
        ("a.xlsx", Some(AttachmentFormat::Excel)),
        ("a.pptx", Some(AttachmentFormat::PowerPoint)),
        ("a.zip", None),
    ] {
        let format = detect(name, b"PK\x03\x04");

        assert_eq!(format, expected, "{name}");
    }
}

#[test]
fn other_files_are_refused() {
    for (name, data) in [
        ("a.exe", &b"MZ\x90\0\x03"[..]),
        ("a.heic", b"\0\0\0\x18ftypheic"),
        ("a.m4a", b"\0\0\0\x18ftypM4A "),
        ("empty.txt", b""),
    ] {
        let format = detect(name, data);

        assert_eq!(format, None, "{name}");
    }
}
