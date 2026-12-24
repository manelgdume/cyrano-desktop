use crate::response::UsageTotalResponse;
use cyrano_application::response::ProviderUsage;
use cyrano_domain::entities::ModelUsage;

/// What the models of a provider have used.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUsageResponse {
    pub id: String,
    pub label: String,
    pub total: UsageTotalResponse,
    pub models: Vec<ModelUsageResponse>,
}

#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelUsageResponse {
    pub model_id: String,
    pub total: UsageTotalResponse,
}

impl From<ProviderUsage> for ProviderUsageResponse {
    fn from(provider: ProviderUsage) -> Self {
        Self {
            id: provider.id,
            label: provider.label,
            total: provider.total.into(),
            models: provider.models.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<ModelUsage> for ModelUsageResponse {
    fn from(usage: ModelUsage) -> Self {
        Self {
            model_id: usage.model.model_id,
            total: usage.total.into(),
        }
    }
}
