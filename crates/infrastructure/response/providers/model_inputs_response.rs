use cyrano_domain::value_objects::ModelInputs;
use serde::Serialize;

/// The files a model takes as they are.
#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelInputsResponse {
    pub images: bool,
    pub pdfs: bool,
    pub videos: bool,
}

impl From<ModelInputs> for ModelInputsResponse {
    fn from(inputs: ModelInputs) -> Self {
        let ModelInputs { images, pdfs, videos } = inputs;
        Self { images, pdfs, videos }
    }
}
