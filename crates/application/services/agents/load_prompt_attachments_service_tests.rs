use super::*;
use crate::response::ListAllModelsServiceResponse;
use crate::services::MockListAllModelsService;
use cyrano_domain::entities::{AttachmentId, Message, MessageId, ModelInfo, SessionId};
use cyrano_domain::exceptions::{StorageError, WorkspaceError};
use cyrano_domain::ports::MockExtractDocumentText;
use cyrano_domain::repositories::MockAttachmentRepository;
use cyrano_domain::value_objects::{Block, Role};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const FILE: AttachmentId = AttachmentId(Uuid::from_u128(2));
/// By its docs, it takes no video.
const OPUS: &str = "anthropic/claude-opus-5-5";

/// Its data is kept, unless it is gone.
fn kept(data: Option<&[u8]>) -> MockAttachmentRepository {
    let data = data.map(<[u8]>::to_vec);
    let mut attachments = MockAttachmentRepository::default();
    attachments
        .expect_get()
        .with(eq(SESSION), eq(FILE))
        .times(1)
        .return_once(|_, _| Ok(data));
    attachments
}

/// The provider says that `OPUS` takes these files; `None` when it says nothing.
fn listed(inputs: Option<ModelInputs>) -> MockListAllModelsService {
    let model = |key: &str, inputs| ModelInfo {
        model: ModelRef::parse(key).unwrap(),
        label: key.into(),
        context_window: 1000,
        local: false,
        options: Default::default(),
        inputs,
    };
    let other = model("ollama/llama", Some(ModelInputs::default()));
    let listed = vec![other, model(OPUS, inputs)];
    let mut models = MockListAllModelsService::default();
    models
        .expect_execute()
        .times(1)
        .return_once(|| Ok(ListAllModelsServiceResponse { models: listed }));
    models
}

fn takes_all() -> MockListAllModelsService {
    listed(Some(ModelInputs {
        images: true,
        pdfs: true,
        videos: true,
    }))
}

fn file(format: AttachmentFormat) -> Attachment {
    Attachment {
        id: FILE,
        name: "file".into(),
        format,
        size: 1,
    }
}

fn message(block: Block) -> Message {
    Message {
        id: MessageId(Uuid::nil()),
        session_id: SESSION,
        role: Role::User,
        blocks: vec![block],
        model: None,
        usage: None,
        provider_state: None,
        created_at: OffsetDateTime::UNIX_EPOCH,
    }
}

/// What `OPUS` gets of a conversation with this block.
async fn load(
    attachments: MockAttachmentRepository,
    extract_text: MockExtractDocumentText,
    models: MockListAllModelsService,
    block: Block,
) -> Result<PromptAttachments, DomainError> {
    let service = LoadPromptAttachmentsService::new(LoadPromptAttachmentsServiceDeps {
        attachments: Arc::new(attachments),
        extract_text: Arc::new(extract_text),
        models: Arc::new(models),
    });
    let request = LoadPromptAttachmentsServiceRequest {
        history: &[message(block)],
        model: &ModelRef::parse(OPUS).unwrap(),
    };
    Ok(service.execute(request).await?.attachments)
}

/// What a model that takes everything gets of this file with this data.
async fn load_file(attachment: Attachment, data: &[u8]) -> PromptAttachments {
    let extract_text = MockExtractDocumentText::default();
    let block = Block::Attachment { attachment };
    load(kept(Some(data)), extract_text, takes_all(), block)
        .await
        .unwrap()
}

/// The text the model reads of a text file with this data.
async fn read(data: &[u8]) -> String {
    let mut parts = load_file(file(AttachmentFormat::Text), data).await.0;
    match parts.remove(&FILE) {
        Some(PromptPart::Text(text)) => text,
        other => panic!("not a text: {other:?}"),
    }
}

#[tokio::test]
async fn pictures_pdfs_and_videos_go_as_they_are() {
    type Part = fn(Attachment, Vec<u8>) -> PromptPart;
    let image: Part = |attachment, data| PromptPart::Image { attachment, data };
    let pdf: Part = |attachment, data| PromptPart::Pdf { attachment, data };
    let video: Part = |attachment, data| PromptPart::Video { attachment, data };
    for (format, part) in [
        (AttachmentFormat::Png, image),
        (AttachmentFormat::Webp, image),
        (AttachmentFormat::Pdf, pdf),
        (AttachmentFormat::Mp4, video),
        (AttachmentFormat::Webm, video),
    ] {
        let sent = load_file(file(format), b"data").await;

        let expected = [(FILE, part(file(format), b"data".to_vec()))];
        assert_eq!(sent, PromptAttachments(expected.into()), "{format:?}");
    }
}

#[tokio::test]
async fn a_text_file_goes_as_text_under_its_name() {
    let text = read(b"Hello").await;

    let expected = "[Attached document: file]\n<document name=\"file\">\nHello\n</document>";
    assert_eq!(text, expected);
}

#[tokio::test]
async fn an_office_document_goes_as_its_text() {
    for format in [
        AttachmentFormat::Word,
        AttachmentFormat::Excel,
        AttachmentFormat::PowerPoint,
    ] {
        let mut extract_text = MockExtractDocumentText::default();
        extract_text
            .expect_execute()
            .withf(move |input| input.format == format && input.data == b"zipped")
            .times(1)
            .returning(|_| Ok("Hello".into()));
        let block = Block::Attachment {
            attachment: file(format),
        };

        let sent = load(kept(Some(b"zipped")), extract_text, takes_all(), block).await;

        let text = "[Attached document: file]\n<document name=\"file\">\nHello\n</document>";
        let expected = [(FILE, PromptPart::Text(text.into()))];
        assert_eq!(sent, Ok(PromptAttachments(expected.into())), "{format:?}");
    }
}

/// It is not even read. The docs count when the provider does not say.
#[tokio::test]
async fn a_file_that_the_model_does_not_take_is_left_out() {
    let pictures_only = ModelInputs {
        images: true,
        ..ModelInputs::default()
    };
    for (format, inputs) in [
        (AttachmentFormat::Pdf, Some(pictures_only)),
        (AttachmentFormat::Mp4, None),
    ] {
        let block = Block::Attachment {
            attachment: file(format),
        };

        let sent = load(
            MockAttachmentRepository::default(),
            MockExtractDocumentText::default(),
            listed(inputs),
            block,
        )
        .await;

        assert_eq!(sent, Ok(PromptAttachments::default()), "{format:?}");
    }
}

#[tokio::test]
async fn a_file_that_is_gone_is_left_out() {
    let block = Block::Attachment {
        attachment: file(AttachmentFormat::Png),
    };

    let sent = load(kept(None), MockExtractDocumentText::default(), takes_all(), block).await;

    assert_eq!(sent, Ok(PromptAttachments::default()));
}

#[tokio::test]
async fn a_damaged_document_is_left_out() {
    let mut extract_text = MockExtractDocumentText::default();
    extract_text
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("not a document")));
    let block = Block::Attachment {
        attachment: file(AttachmentFormat::Word),
    };

    let sent = load(kept(Some(b"broken")), extract_text, takes_all(), block).await;

    assert_eq!(sent, Ok(PromptAttachments::default()));
}

/// Spreadsheets still export CSV in Latin-1.
#[tokio::test]
async fn text_that_is_not_utf_8_is_read_as_latin_1() {
    for data in ["año".as_bytes(), b"a\xF1o"] {
        let text = read(data).await;

        assert!(text.contains("\naño\n"), "{data:?}: {text}");
    }
}

#[tokio::test]
async fn a_long_document_is_cut_between_characters_and_says_so() {
    let limit = LoadPromptAttachmentsService::MAX_CHARS;
    for (chars, cut) in [(limit, false), (limit + 1, true)] {
        let text = read("ñ".repeat(chars).as_bytes()).await;

        assert_eq!(text.matches('ñ').count(), limit, "{chars} characters");
        assert_eq!(text.contains("it was cut here"), cut, "{chars} characters");
    }
}

/// Listing the models may call every provider.
#[tokio::test]
async fn a_conversation_without_files_does_not_ask_for_the_models() {
    let sent = load(
        MockAttachmentRepository::default(),
        MockExtractDocumentText::default(),
        MockListAllModelsService::default(),
        Block::Text { text: "Hi".into() },
    )
    .await;

    assert_eq!(sent, Ok(PromptAttachments::default()));
}

#[tokio::test]
async fn a_storage_failure_is_passed_on() {
    let mut attachments = MockAttachmentRepository::default();
    attachments
        .expect_get()
        .times(1)
        .returning(|_, _| Err(StorageError::unavailable("disk full")));
    let block = Block::Attachment {
        attachment: file(AttachmentFormat::Png),
    };

    let error = load(
        attachments,
        MockExtractDocumentText::default(),
        takes_all(),
        block,
    )
    .await
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}
