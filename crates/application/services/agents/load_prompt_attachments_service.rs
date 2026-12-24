use crate::request::LoadPromptAttachmentsServiceRequest;
use crate::response::LoadPromptAttachmentsServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ListAllModelsService;
use cyrano_domain::entities::{Attachment, PromptAttachments};
use cyrano_domain::ports::{ExtractDocumentText, ExtractDocumentTextInput};
use cyrano_domain::repositories::AttachmentRepository;
use cyrano_domain::request::GetModelInputsServiceRequest;
use cyrano_domain::services::GetModelInputsService;
use cyrano_domain::value_objects::{AttachmentFormat, ModelInputs, ModelRef, PromptPart};
use cyrano_shared::errors::DomainError;
use std::collections::HashMap;
use std::sync::Arc;

/// What [`LoadPromptAttachmentsService`] needs.
pub struct LoadPromptAttachmentsServiceDeps {
    pub attachments: Arc<dyn AttachmentRepository>,
    pub extract_text: Arc<dyn ExtractDocumentText>,
    pub models: Arc<ListAllModelsService>,
}

/// Reads the files of a conversation as its model takes them: pictures, PDFs and videos as
/// they are, documents as text. A file the model does not take (it was sent to another one)
/// leaves a note, so the conversation can go on.
pub struct LoadPromptAttachmentsService {
    deps: LoadPromptAttachmentsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl LoadPromptAttachmentsService {
    pub fn new(deps: LoadPromptAttachmentsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: LoadPromptAttachmentsServiceRequest<'a>,
    ) -> Result<LoadPromptAttachmentsServiceResponse, DomainError> {
        let LoadPromptAttachmentsServiceRequest { history, model } = request;
        let mut parts = HashMap::new();
        if history
            .iter()
            .all(|message| message.attachments().next().is_none())
        {
            return Ok(LoadPromptAttachmentsServiceResponse {
                attachments: PromptAttachments(parts),
            });
        }
        let inputs = self.inputs_of(model).await?;
        for message in history {
            for attachment in message
                .attachments()
                .filter(|attachment| inputs.takes(attachment.format))
            {
                let data = self
                    .deps
                    .attachments
                    .get(message.session_id, attachment.id)
                    .await?;
                if let Some(part) = data.and_then(|data| self.part(attachment, data)) {
                    parts.insert(attachment.id, part);
                }
            }
        }
        Ok(LoadPromptAttachmentsServiceResponse {
            attachments: PromptAttachments(parts),
        })
    }
}

impl LoadPromptAttachmentsService {
    /// Characters of a document that reach the model.
    const MAX_CHARS: usize = 200_000;

    /// What the provider's model list says, or else the docs.
    async fn inputs_of(&self, model: &ModelRef) -> Result<ModelInputs, DomainError> {
        let listed = self.deps.models.execute().await?.models;
        Ok(listed
            .into_iter()
            .find(|listed_model| &listed_model.model == model)
            .and_then(|listed_model| listed_model.inputs)
            .unwrap_or_else(|| {
                GetModelInputsService::new()
                    .execute(GetModelInputsServiceRequest { model })
                    .inputs
            }))
    }

    /// `None` when a document can't be read any more.
    fn part(&self, attachment: &Attachment, data: Vec<u8>) -> Option<PromptPart> {
        let format = attachment.format;
        let attachment = attachment.clone();
        match format {
            AttachmentFormat::Png
            | AttachmentFormat::Jpeg
            | AttachmentFormat::Gif
            | AttachmentFormat::Webp => Some(PromptPart::Image { attachment, data }),
            AttachmentFormat::Pdf => Some(PromptPart::Pdf { attachment, data }),
            AttachmentFormat::Mp4
            | AttachmentFormat::Mov
            | AttachmentFormat::Webm
            | AttachmentFormat::Avi
            | AttachmentFormat::Mpeg => Some(PromptPart::Video { attachment, data }),
            AttachmentFormat::Text => Some(Self::document(&attachment, &Self::decode(data))),
            AttachmentFormat::Word | AttachmentFormat::Excel | AttachmentFormat::PowerPoint => self
                .deps
                .extract_text
                .execute(ExtractDocumentTextInput { format, data: &data })
                .ok()
                .map(|text| Self::document(&attachment, &text)),
        }
    }

    /// UTF-8, or Latin-1 when it is not (spreadsheets still export CSV that way).
    fn decode(data: Vec<u8>) -> String {
        String::from_utf8(data)
            .unwrap_or_else(|error| error.into_bytes().into_iter().map(char::from).collect())
    }

    fn document(attachment: &Attachment, text: &str) -> PromptPart {
        let name = &attachment.name;
        let (text, cut) = match text.char_indices().nth(Self::MAX_CHARS) {
            Some((end, _)) => (
                &text[..end],
                "\n[The document goes on: it was cut here for its length.]",
            ),
            None => (text, ""),
        };
        PromptPart::Text(format!(
            "{}\n<document name=\"{name}\">\n{text}{cut}\n</document>",
            attachment.label()
        ))
    }
}

#[cfg(test)]
#[path = "load_prompt_attachments_service_tests.rs"]
mod tests;
