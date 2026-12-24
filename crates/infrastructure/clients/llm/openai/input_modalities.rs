//! The files a model takes, where a provider's model list says so.

use cyrano_domain::value_objects::ModelInputs;
use cyrano_shared::json::{Lenient, LenientList};
use serde::Deserialize;
use serde_json::Value;

/// An item of a Models API list, as far as its inputs go.
#[derive(Default, Deserialize)]
#[serde(default)]
struct ListedModel {
    architecture: Lenient<Architecture>,
    input_modalities: LenientList<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Architecture {
    input_modalities: LenientList<String>,
}

pub(super) struct InputModalities;

impl InputModalities {
    /// `entry` is one item of a Models API list: `architecture.input_modalities` (OpenRouter)
    /// or `input_modalities`. `None` when it says nothing.
    pub(super) fn of(entry: &Value) -> Option<ModelInputs> {
        let model: ListedModel = Lenient::read(entry);
        let modalities = model
            .architecture
            .input_modalities
            .listed()
            .or(model.input_modalities.listed())?;
        let takes = |kind: &str| modalities.iter().any(|modality| modality == kind);
        Some(ModelInputs {
            images: takes("image"),
            pdfs: takes("file"),
            videos: takes("video"),
        })
    }
}

#[cfg(test)]
#[path = "input_modalities_tests.rs"]
mod tests;
