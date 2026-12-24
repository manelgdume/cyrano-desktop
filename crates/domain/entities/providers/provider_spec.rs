use crate::value_objects::{ModelFamily, ProviderKind};
use serde::{Deserialize, Serialize};

/// A provider the app knows about: how to reach it and what the UI says about it. The cloud
/// providers live in [`ProviderSpec::catalog`]; adding one is adding an entry there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSpec {
    pub id: String,
    pub label: String,
    pub kind: ProviderKind,
    pub family: ModelFamily,
    pub base_url: Option<String>,
    /// Whether calls need an API key from the secret store.
    pub needs_key: bool,
    pub local: bool,
    /// What it offers, in a few words.
    pub hint: Option<String>,
    /// How its keys start, as a placeholder: `sk-ant-…`.
    pub key_placeholder: Option<String>,
    /// What its Fast tier means, where it has one.
    pub speed_hint: Option<String>,
}

impl ProviderSpec {
    pub const ANTHROPIC: &'static str = "anthropic";
    pub const OPENAI: &'static str = "openai";
    pub const GOOGLE: &'static str = "google";
    pub const XAI: &'static str = "xai";
    pub const DEEPSEEK: &'static str = "deepseek";
    pub const OPENROUTER: &'static str = "openrouter";
    /// The local Ollama server.
    pub const OLLAMA: &'static str = "ollama";

    /// The cloud providers, configured with an API key in Settings › Models.
    #[expect(clippy::too_many_lines, reason = "the list of every provider")]
    pub fn catalog() -> Vec<ProviderSpec> {
        let cloud = |id: &str, label: &str, kind, family, base_url: Option<&str>, hint: &str, key: &str| {
            ProviderSpec {
                id: id.into(),
                label: label.into(),
                kind,
                family,
                base_url: base_url.map(Into::into),
                needs_key: true,
                local: false,
                hint: Some(hint.into()),
                key_placeholder: Some(key.into()),
                speed_hint: None,
            }
        };
        vec![
            ProviderSpec {
                speed_hint: Some("Up to 2.5× faster output, at twice the price".into()),
                ..cloud(
                    Self::ANTHROPIC,
                    "Anthropic",
                    ProviderKind::Anthropic,
                    ModelFamily::Claude,
                    None,
                    "Claude Opus, Sonnet and Haiku",
                    "sk-ant-…",
                )
            },
            ProviderSpec {
                speed_hint: Some("Priority processing, at twice the price".into()),
                ..cloud(
                    Self::OPENAI,
                    "OpenAI",
                    ProviderKind::OpenAiResponses,
                    ModelFamily::Gpt,
                    Some("https://api.openai.com/v1"),
                    "GPT and o-series models",
                    "sk-…",
                )
            },
            cloud(
                Self::GOOGLE,
                "Google",
                ProviderKind::Gemini,
                ModelFamily::Gemini,
                Some("https://generativelanguage.googleapis.com/v1beta"),
                "Gemini models",
                "AIza…",
            ),
            // Base URL as given in docs.grok.com (December 2026).
            cloud(
                Self::XAI,
                "xAI",
                ProviderKind::OpenAiResponses,
                ModelFamily::Grok,
                Some("https://api.grok.com/v1"),
                "Grok models",
                "xai-…",
            ),
            cloud(
                Self::DEEPSEEK,
                "DeepSeek",
                ProviderKind::OpenAiCompatible,
                ModelFamily::DeepSeek,
                Some("https://api.deepseek.com"),
                "DeepSeek V4 models, with thinking",
                "sk-…",
            ),
            cloud(
                Self::OPENROUTER,
                "OpenRouter",
                ProviderKind::OpenAiCompatible,
                ModelFamily::Routed,
                Some("https://openrouter.ai/api/v1"),
                "Hundreds of models behind one key",
                "sk-or-…",
            ),
        ]
    }

    /// An OpenAI-compatible server on this machine or the user's network (local servers and
    /// endpoints the user added).
    pub fn local(
        id: impl Into<String>,
        label: impl Into<String>,
        base_url: impl Into<String>,
    ) -> ProviderSpec {
        let id = id.into();
        // Ollama's OpenAI endpoint runs every model in a 4K window; its own API does not.
        let kind = if id == Self::OLLAMA {
            ProviderKind::Ollama
        } else {
            ProviderKind::OpenAiCompatible
        };
        ProviderSpec {
            id,
            label: label.into(),
            kind,
            family: ModelFamily::Open,
            base_url: Some(base_url.into()),
            needs_key: false,
            local: true,
            hint: None,
            key_placeholder: None,
            speed_hint: None,
        }
    }

    /// The family of a provider's models; [`ModelFamily::Open`] for any provider outside the
    /// catalog.
    pub fn family_of(provider_id: &str) -> ModelFamily {
        Self::catalog()
            .into_iter()
            .find(|spec| spec.id == provider_id)
            .map_or(ModelFamily::Open, |spec| spec.family)
    }

    /// Key of the provider's API key in the secret store.
    pub fn secret_key(provider_id: &str) -> String {
        format!("provider:{provider_id}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_ids_are_unique() {
        let catalog = ProviderSpec::catalog();

        let ids: HashSet<&str> = catalog.iter().map(|spec| spec.id.as_str()).collect();

        assert_eq!(ids.len(), catalog.len());
    }

    #[test]
    fn every_provider_of_the_catalog_describes_its_key() {
        for spec in ProviderSpec::catalog() {
            assert!(
                spec.needs_key && spec.hint.is_some() && spec.key_placeholder.is_some(),
                "{}",
                spec.id
            );
        }
    }

    #[test]
    fn a_provider_that_is_not_in_the_catalog_has_open_models() {
        assert_eq!(ProviderSpec::family_of(ProviderSpec::XAI), ModelFamily::Grok);
        assert_eq!(ProviderSpec::family_of("ollama"), ModelFamily::Open);
    }
}
