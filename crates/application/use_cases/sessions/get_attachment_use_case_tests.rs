use super::*;
use cyrano_domain::entities::{AttachmentId, SessionId};
use cyrano_domain::repositories::MockAttachmentRepository;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const FILE: AttachmentId = AttachmentId(Uuid::from_u128(2));

/// Asks for `FILE`, whose contents are kept or not.
async fn get(kept: Option<&[u8]>) -> Result<Vec<u8>, DomainError> {
    let mut attachments = MockAttachmentRepository::default();
    attachments
        .expect_get()
        .with(eq(SESSION), eq(FILE))
        .times(1)
        .return_const(Ok(kept.map(<[u8]>::to_vec)));
    let use_case = GetAttachmentUseCase::new(GetAttachmentUseCaseDeps {
        attachments: Arc::new(attachments),
    });
    let request = GetAttachmentUseCaseRequest {
        session_id: SESSION,
        attachment_id: FILE,
    };
    Ok(use_case.execute(request).await?.data)
}

#[tokio::test]
async fn it_gives_the_contents_of_the_file() {
    assert_eq!(get(Some(b"notes")).await, Ok(b"notes".to_vec()));
}

#[tokio::test]
async fn a_file_that_is_gone_says_so() {
    let error = get(None).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("its file is gone"), "{error}");
}
