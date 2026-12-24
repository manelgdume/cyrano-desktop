use async_trait::async_trait;
use cyrano_domain::entities::{AttachmentId, SessionId};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::repositories::AttachmentRepository;
use std::io::ErrorKind;
use std::path::PathBuf;
use tokio::fs;

/// What [`FileAttachmentRepository`] needs.
pub struct FileAttachmentRepositoryDeps {
    /// Where the attachments go; created when needed.
    pub folder: PathBuf,
}

/// Attachments as files, `<folder>/<session>/<attachment>`: too large for the database.
pub struct FileAttachmentRepository {
    deps: FileAttachmentRepositoryDeps,
}

impl FileAttachmentRepository {
    pub fn new(deps: FileAttachmentRepositoryDeps) -> Self {
        Self { deps }
    }

    fn folder(&self, session_id: SessionId) -> PathBuf {
        self.deps.folder.join(session_id.to_string())
    }

    fn path(&self, session_id: SessionId, id: AttachmentId) -> PathBuf {
        self.folder(session_id).join(id.to_string())
    }

    /// Deleting what is not there is fine.
    fn gone(result: std::io::Result<()>) -> StorageResult<()> {
        match result {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(StorageError::unavailable(error)),
            _ => Ok(()),
        }
    }
}

#[async_trait]
impl AttachmentRepository for FileAttachmentRepository {
    async fn save(&self, session_id: SessionId, id: AttachmentId, data: &[u8]) -> StorageResult<()> {
        fs::create_dir_all(self.folder(session_id))
            .await
            .map_err(StorageError::unavailable)?;
        fs::write(self.path(session_id, id), data)
            .await
            .map_err(StorageError::unavailable)
    }

    async fn get(&self, session_id: SessionId, id: AttachmentId) -> StorageResult<Option<Vec<u8>>> {
        match fs::read(self.path(session_id, id)).await {
            Ok(data) => Ok(Some(data)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(StorageError::unavailable(error)),
        }
    }

    async fn copy(&self, id: AttachmentId, from: SessionId, to: SessionId) -> StorageResult<()> {
        match self.get(from, id).await? {
            Some(data) => self.save(to, id, &data).await,
            None => Ok(()),
        }
    }

    async fn delete(&self, session_id: SessionId, id: AttachmentId) -> StorageResult<()> {
        Self::gone(fs::remove_file(self.path(session_id, id)).await)
    }

    async fn delete_by_session(&self, session_id: SessionId) -> StorageResult<()> {
        Self::gone(fs::remove_dir_all(self.folder(session_id)).await)
    }
}

#[cfg(test)]
#[path = "file_attachment_repository_tests.rs"]
mod tests;
