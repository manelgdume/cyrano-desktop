use crate::request::GetAttachmentUseCaseRequest;
use crate::response::GetAttachmentUseCaseResponse;
use cyrano_domain::exceptions::SessionError;
use cyrano_domain::repositories::AttachmentRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetAttachmentUseCase`] needs.
pub struct GetAttachmentUseCaseDeps {
    pub attachments: Arc<dyn AttachmentRepository>,
}

/// The contents of a file sent in a prompt, to show it or send it again.
pub struct GetAttachmentUseCase {
    deps: GetAttachmentUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetAttachmentUseCase {
    pub fn new(deps: GetAttachmentUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetAttachmentUseCaseRequest,
    ) -> Result<GetAttachmentUseCaseResponse, DomainError> {
        let GetAttachmentUseCaseRequest {
            session_id,
            attachment_id,
        } = request;
        let data = self
            .deps
            .attachments
            .get(session_id, attachment_id)
            .await?
            .ok_or_else(|| SessionError::InvalidValue {
                field: "attachment",
                reason: "its file is gone".into(),
            })?;
        Ok(GetAttachmentUseCaseResponse { data })
    }
}

#[cfg(test)]
#[path = "get_attachment_use_case_tests.rs"]
mod tests;
