use crate::ipc::IpcError;
use base64::prelude::{Engine, BASE64_STANDARD};
use cyrano_domain::entities::NewAttachment;
use serde::Deserialize;

/// A file for a prompt.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NewAttachmentRequest {
    pub name: String,
    /// The contents, in base64.
    pub data: String,
}

impl TryFrom<NewAttachmentRequest> for NewAttachment {
    type Error = IpcError;

    fn try_from(attachment: NewAttachmentRequest) -> Result<Self, IpcError> {
        let NewAttachmentRequest { name, data } = attachment;
        let data = BASE64_STANDARD
            .decode(data)
            .map_err(|_| IpcError::invalid_input(format!("`{name}` is not valid base64")))?;
        Ok(Self { name, data })
    }
}
