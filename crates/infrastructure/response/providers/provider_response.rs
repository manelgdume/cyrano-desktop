use cyrano_application::use_cases::providers::ProviderStatus;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProviderResponse {
    pub id: String,
    pub label: String,
    /// anthropic, openai_compatible, openai_responses, gemini, ollama
    pub kind: String,
    pub base_url: Option<String>,
    pub needs_key: bool,
    pub local: bool,
    pub has_key: bool,
    /// What it offers, in a few words.
    pub hint: Option<String>,
    /// How its keys start: `sk-ant-…`.
    pub key_placeholder: Option<String>,
    /// What its Fast tier means, where it has one.
    pub speed_hint: Option<String>,
}

impl From<ProviderStatus> for ProviderResponse {
    fn from(status: ProviderStatus) -> Self {
        Self {
            id: status.spec.id,
            label: status.spec.label,
            kind: status.spec.kind.as_str().into(),
            base_url: status.spec.base_url,
            needs_key: status.spec.needs_key,
            local: status.spec.local,
            has_key: status.has_key,
            hint: status.spec.hint,
            key_placeholder: status.spec.key_placeholder,
            speed_hint: status.spec.speed_hint,
        }
    }
}
