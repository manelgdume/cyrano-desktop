use crate::value_objects::{ModelFamily, ProviderKind};

/// How to reach a provider: what every LLM port call gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderConfig {
    pub id: String,
    /// Its name, for error messages.
    pub label: String,
    pub kind: ProviderKind,
    pub family: ModelFamily,
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub local: bool,
}

impl ProviderConfig {
    /// Whether its models cost nothing. An endpoint of the user's that asks for a key may be a
    /// paid gateway.
    pub fn is_free(&self) -> bool {
        self.local && self.api_key.is_none()
    }
}
