use super::*;
use uuid::Uuid;

#[tokio::test]
async fn a_fork_keeps_its_copy_when_the_source_goes() {
    let dir = tempfile::tempdir().unwrap();
    let repo = FileAttachmentRepository::new(FileAttachmentRepositoryDeps {
        folder: dir.path().join("attachments"),
    });
    let (source, fork) = (SessionId(Uuid::from_u128(1)), SessionId(Uuid::from_u128(2)));
    let (kept, deleted) = (AttachmentId(Uuid::from_u128(3)), AttachmentId(Uuid::from_u128(4)));
    repo.save(source, kept, b"one").await.unwrap();
    repo.save(source, deleted, b"two").await.unwrap();
    repo.copy(kept, source, fork).await.unwrap();

    repo.delete(source, deleted).await.unwrap();
    assert_eq!(repo.get(source, deleted).await.unwrap(), None);

    // Deleting it twice is not an error.
    repo.delete_by_session(source).await.unwrap();
    repo.delete_by_session(source).await.unwrap();
    assert_eq!(repo.get(source, kept).await.unwrap(), None);
    assert_eq!(repo.get(fork, kept).await.unwrap(), Some(b"one".to_vec()));
}
