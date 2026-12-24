use super::*;
use cyrano_domain::entities::SessionId;
use cyrano_domain::exceptions::{StorageError, WorkspaceError};
use cyrano_domain::ports::{MockExtractDocumentText, MockGenerateId};
use cyrano_domain::repositories::MockAttachmentRepository;
use cyrano_domain::value_objects::AttachmentFormat;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const FIRST: Uuid = Uuid::from_u128(2);
const SECOND: Uuid = Uuid::from_u128(3);
const ZIP: &[u8] = b"PK\x03\x04";

fn file(name: &str, data: impl Into<Vec<u8>>) -> NewAttachment {
    NewAttachment {
        name: name.into(),
        data: data.into(),
    }
}

/// Gives these ids, in order.
fn ids(given: &[Uuid]) -> MockGenerateId {
    let mut order = Sequence::new();
    let mut ids = MockGenerateId::default();
    for id in given {
        ids.expect_execute()
            .times(1)
            .in_sequence(&mut order)
            .return_const(*id);
    }
    ids
}

/// Stores `files` for `SESSION`.
async fn store(
    attachments: MockAttachmentRepository,
    extract_text: MockExtractDocumentText,
    ids: MockGenerateId,
    files: Vec<NewAttachment>,
) -> Result<Vec<Attachment>, DomainError> {
    let service = StoreAttachmentsService::new(StoreAttachmentsServiceDeps {
        attachments: Arc::new(attachments),
        extract_text: Arc::new(extract_text),
        ids: Arc::new(ids),
    });
    let response = service
        .execute(StoreAttachmentsServiceRequest {
            session_id: SESSION,
            files,
        })
        .await?;
    Ok(response.attachments)
}

#[tokio::test]
async fn files_are_told_apart_and_kept_for_the_session() {
    let mut attachments = MockAttachmentRepository::default();
    for (id, data) in [(FIRST, &b"\x89PNG"[..]), (SECOND, b"# Hi!")] {
        attachments
            .expect_save()
            .withf(move |session, attachment, saved| {
                *session == SESSION && *attachment == AttachmentId(id) && saved == data
            })
            .times(1)
            .returning(|_, _, _| Ok(()));
    }

    let stored = store(
        attachments,
        MockExtractDocumentText::default(),
        ids(&[FIRST, SECOND]),
        vec![file("a.png", b"\x89PNG"), file("a.md", b"# Hi!")],
    )
    .await;

    let picture = Attachment {
        id: AttachmentId(FIRST),
        name: "a.png".into(),
        format: AttachmentFormat::Png,
        size: 4,
    };
    let notes = Attachment {
        id: AttachmentId(SECOND),
        name: "a.md".into(),
        format: AttachmentFormat::Text,
        size: 5,
    };
    assert_eq!(stored, Ok(vec![picture, notes]));
}

#[tokio::test]
async fn an_office_file_that_can_be_read_is_kept() {
    let mut extract_text = MockExtractDocumentText::default();
    extract_text
        .expect_execute()
        .withf(|input| input.format == AttachmentFormat::Word && input.data == ZIP)
        .times(1)
        .returning(|_| Ok("The plan".into()));
    let mut attachments = MockAttachmentRepository::default();
    attachments
        .expect_save()
        .with(eq(SESSION), eq(AttachmentId(FIRST)), eq(ZIP))
        .times(1)
        .returning(|_, _, _| Ok(()));

    let stored = store(
        attachments,
        extract_text,
        ids(&[FIRST]),
        vec![file("a.docx", ZIP)],
    )
    .await
    .unwrap();

    assert_eq!(stored[0].format, AttachmentFormat::Word);
}

#[tokio::test]
async fn one_bad_file_stores_none() {
    let too_large = vec![b'a'; 20 * 1024 * 1024 + 1];
    for (bad, reason) in [
        (file("a.exe", b"MZ\0"), "a.exe can't be attached"),
        (
            file("a.txt", too_large),
            "a.txt is too large to attach: the limit is 20 MB",
        ),
        (file("a.docx", ZIP), "a.docx could not be read"),
    ] {
        let mut extract_text = MockExtractDocumentText::default();
        extract_text
            .expect_execute()
            .returning(|_| Err(WorkspaceError::io("not a zip")));

        let error = store(
            MockAttachmentRepository::default(),
            extract_text,
            ids(&[FIRST]),
            vec![file("ok.md", b"ok"), bad],
        )
        .await
        .unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{reason}");
        assert!(error.message.contains(reason), "{error}");
    }
}

#[tokio::test]
async fn too_many_files_are_refused() {
    let error = store(
        MockAttachmentRepository::default(),
        MockExtractDocumentText::default(),
        MockGenerateId::default(),
        vec![file("a.md", b"# Hi!"); 51],
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("at most 50 files"), "{error}");
}

#[tokio::test]
async fn a_file_that_can_not_be_saved_stops_the_rest() {
    let mut attachments = MockAttachmentRepository::default();
    attachments
        .expect_save()
        .times(1)
        .returning(|_, _, _| Err(StorageError::unavailable("disk full")));

    let error = store(
        attachments,
        MockExtractDocumentText::default(),
        ids(&[FIRST, SECOND]),
        vec![file("a.md", b"a"), file("b.md", b"b")],
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
