use serde::{Deserialize, Serialize};

/// Opaque payload a provider needs to replay its own turn exactly (signed thinking
/// blocks, fallback blocks…). Only the provider that wrote it reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderState {
    pub provider: String,
    pub data: String,
}
