//! Which entries of a provider's model list generate text. The Models APIs list every model a
//! key can use (embeddings, speech, transcription, images, video, moderation…); Cyrano lists
//! only the ones an agent can chat with.

use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::Value;

/// An item of a Models API list, as far as its outputs go.
#[derive(Default, Deserialize)]
#[serde(default)]
struct ListedModel {
    #[serde(rename = "type")]
    kind: Lenient<Option<String>>,
    architecture: Lenient<Architecture>,
    output_modalities: LenientList<Option<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Architecture {
    output_modalities: LenientList<Option<String>>,
    /// `text+image->text`.
    modality: Lenient<String>,
}

pub(crate) struct TextModels;

impl TextModels {
    /// Name fragments of models that don't generate text, or only through an API of their
    /// own (realtime, live audio, search, computer use).
    const NOT_TEXT: [&'static str; 31] = [
        "embed",
        "rerank",
        "whisper",
        "transcribe",
        "tts",
        "speech",
        "audio",
        "realtime",
        "-live",
        "dall-e",
        "image",
        "imagen",
        "imagine",
        "video",
        "veo",
        "sora",
        "lyria",
        "music",
        "moderation",
        "guard",
        "search",
        "computer-use",
        "robotics",
        "ocr",
        "clip",
        "turbo-instruct",
        "babbage",
        "davinci",
        "aqa",
        "deep-research",
        "translate",
    ];

    /// Whether `entry`, one item of a Models API list whose id is `id`, generates text.
    /// Metadata wins where the API gives it (OpenRouter's `architecture`, a `type` field);
    /// otherwise the name decides.
    pub(crate) fn includes(id: &str, entry: &Value) -> bool {
        let model: ListedModel = Lenient::read(entry);
        if let Some(output) = Self::output_modalities(&model) {
            if output.is_empty() || output.iter().any(|modality| *modality != "text") {
                return false;
            }
        }
        if let Some(kind) = model.kind.as_deref() {
            if !matches!(kind, "chat" | "language" | "llm" | "vlm" | "text" | "model") {
                return false;
            }
        }
        let id = id.to_ascii_lowercase();
        !Self::NOT_TEXT.iter().any(|fragment| id.contains(fragment))
    }

    /// What the model outputs, where the entry says: `architecture.output_modalities` or
    /// `output_modalities` (an array), or the part after `->` of `architecture.modality`.
    fn output_modalities(model: &ListedModel) -> Option<Vec<&str>> {
        let architecture = &model.architecture;
        let listed = architecture
            .output_modalities
            .listed()
            .or(model.output_modalities.listed());
        if let Some(modalities) = listed {
            return Some(modalities.iter().flatten().map(String::as_str).collect());
        }
        let (_, output) = architecture.modality.split_once("->")?;
        Some(output.split('+').map(str::trim).collect())
    }
}

#[cfg(test)]
#[path = "text_models_tests.rs"]
mod tests;
