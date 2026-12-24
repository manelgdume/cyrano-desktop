use super::*;
use cyrano_domain::entities::AttachmentId;
use cyrano_domain::value_objects::AttachmentFormat;

#[test]
fn a_file_goes_as_a_url_that_holds_it() {
    let attachment = Attachment {
        id: AttachmentId(uuid::Uuid::nil()),
        name: "a.png".into(),
        format: AttachmentFormat::Png,
        size: 3,
    };

    let url = EncodedFile::data_url(&attachment, &[1, 2, 3]);

    assert_eq!(url, "data:image/png;base64,AQID");
}
