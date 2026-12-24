use crate::entities::CustomEndpointId;
use serde::{Deserialize, Serialize};

/// An OpenAI-compatible endpoint the user added (vLLM, a gateway…). Its key, if any, lives
/// in the secret store under the provider id `custom-<id>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomEndpoint {
    pub id: CustomEndpointId,
    pub name: String,
    pub base_url: String,
}

impl CustomEndpoint {
    pub fn provider_id(&self) -> String {
        Self::provider_id_of(self.id)
    }

    /// The provider id of an endpoint, which outlives it in the secret store.
    pub fn provider_id_of(id: CustomEndpointId) -> String {
        format!("custom-{id}")
    }
}
