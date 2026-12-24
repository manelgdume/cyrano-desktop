use crate::response::{n32, EffortResponse, ModelInputsResponse};
use cyrano_domain::entities::ModelInfo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelResponse {
    /// `provider/model`
    pub key: String,
    pub provider: String,
    pub model_id: String,
    pub label: String,
    pub context_window: u32,
    pub local: bool,
    /// Reasoning levels the model accepts, lowest first; empty when it has none.
    pub efforts: Vec<EffortResponse>,
    /// Has a faster, pricier tier.
    pub fast: bool,
    /// Context compaction thresholds in input tokens, lowest first; empty when the API has
    /// none for this model.
    pub compaction: Vec<u32>,
    /// The files it takes; text and Office documents reach every model as text.
    pub inputs: ModelInputsResponse,
}

impl From<ModelInfo> for ModelResponse {
    fn from(info: ModelInfo) -> Self {
        Self {
            key: info.model.key(),
            provider: info.model.provider,
            model_id: info.model.model_id,
            label: info.label,
            context_window: n32(info.context_window),
            local: info.local,
            efforts: info.options.efforts.into_iter().map(Into::into).collect(),
            fast: info.options.fast,
            compaction: info.options.compaction.into_iter().map(n32).collect(),
            inputs: info.inputs.unwrap_or_default().into(),
        }
    }
}
