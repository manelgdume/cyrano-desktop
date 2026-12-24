use crate::request::StoreAttachmentsServiceRequest;
use crate::response::StoreAttachmentsServiceResponse;
use cyrano_domain::entities::{Attachment, AttachmentId, NewAttachment};
use cyrano_domain::exceptions::SessionError;
use cyrano_domain::ports::{ExtractDocumentText, ExtractDocumentTextInput, GenerateId};
use cyrano_domain::repositories::AttachmentRepository;
use cyrano_domain::request::DetectAttachmentFormatServiceRequest;
use cyrano_domain::services::DetectAttachmentFormatService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`StoreAttachmentsService`] needs.
pub struct StoreAttachmentsServiceDeps {
    pub attachments: Arc<dyn AttachmentRepository>,
    pub extract_text: Arc<dyn ExtractDocumentText>,
    pub ids: Arc<dyn GenerateId>,
}

/// Checks the files of a prompt and keeps them for its session. One that can't be attached
/// stops them all, before anything is stored.
pub struct StoreAttachmentsService {
    deps: StoreAttachmentsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl StoreAttachmentsService {
    pub fn new(deps: StoreAttachmentsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: StoreAttachmentsServiceRequest,
    ) -> Result<StoreAttachmentsServiceResponse, DomainError> {
        let StoreAttachmentsServiceRequest { session_id, files } = request;
        if files.len() > Self::MAX_FILES {
            return Err(SessionError::InvalidValue {
                field: "attachments",
                reason: format!("at most {} files", Self::MAX_FILES),
            }
            .into());
        }
        let attachments = files
            .iter()
            .map(|file| self.check(file))
            .collect::<Result<Vec<_>, _>>()?;
        for (attachment, file) in attachments.iter().zip(&files) {
            self.deps
                .attachments
                .save(session_id, attachment.id, &file.data)
                .await?;
        }
        Ok(StoreAttachmentsServiceResponse { attachments })
    }
}

impl StoreAttachmentsService {
    /// A few videos sent as frames, for the models that only see pictures.
    const MAX_FILES: usize = 50;

    fn check(&self, file: &NewAttachment) -> Result<Attachment, SessionError> {
        let NewAttachment { name, data } = file;
        let format = DetectAttachmentFormatService::new()
            .execute(DetectAttachmentFormatServiceRequest { name, data })
            .format
            .ok_or_else(|| SessionError::UnsupportedAttachment(name.clone()))?;
        let size = data.len() as u64;
        let limit = format.max_megabytes();
        if size > limit * 1024 * 1024 {
            return Err(SessionError::AttachmentTooLarge {
                name: name.clone(),
                limit,
            });
        }
        if format.is_office() {
            self.deps
                .extract_text
                .execute(ExtractDocumentTextInput { format, data })
                .map_err(|_| SessionError::UnreadableAttachment(name.clone()))?;
        }
        Ok(Attachment {
            id: AttachmentId(self.deps.ids.execute()),
            name: name.clone(),
            format,
            size,
        })
    }
}

#[cfg(test)]
#[path = "store_attachments_service_tests.rs"]
mod tests;
