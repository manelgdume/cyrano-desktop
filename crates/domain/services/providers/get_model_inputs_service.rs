//! The files each model takes, from each provider's docs (December 2026), for the providers
//! whose model list does not say.

use crate::entities::ProviderSpec;
use crate::request::GetModelInputsServiceRequest;
use crate::response::GetModelInputsServiceResponse;
use crate::value_objects::{ModelFamily, ModelInputs};

#[derive(Debug, Default, Clone, Copy)]
pub struct GetModelInputsService;

impl GetModelInputsService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: GetModelInputsServiceRequest<'_>) -> GetModelInputsServiceResponse {
        let GetModelInputsServiceRequest { model } = request;
        let id = model.model_id.to_ascii_lowercase();
        let inputs = match ProviderSpec::family_of(&model.provider) {
            ModelFamily::Claude => ModelInputs {
                images: true,
                pdfs: true,
                videos: false,
            },
            ModelFamily::Gpt => Self::images_and_pdfs(Self::gpt_sees(&id)),
            ModelFamily::Gemini => ModelInputs {
                images: true,
                pdfs: true,
                videos: true,
            },
            ModelFamily::Grok => Self::only_images(Self::grok_sees(&id)),
            // V4 Flash is the one that takes images.
            ModelFamily::DeepSeek => Self::only_images(id.contains("flash")),
            // OpenRouter's list says it for every model.
            ModelFamily::Routed => ModelInputs::default(),
            ModelFamily::Open => Self::only_images(Self::open_sees(&id)),
        };
        GetModelInputsServiceResponse { inputs }
    }

    fn images_and_pdfs(takes: bool) -> ModelInputs {
        ModelInputs {
            images: takes,
            pdfs: takes,
            videos: false,
        }
    }

    fn only_images(takes: bool) -> ModelInputs {
        ModelInputs {
            images: takes,
            ..ModelInputs::default()
        }
    }

    /// Every chat model since GPT-4 Turbo, but for the first small reasoning ones.
    fn gpt_sees(id: &str) -> bool {
        let blind = id == "gpt-4"
            || [
                "gpt-3",
                "gpt-4-0",
                "gpt-4-32k",
                "o1-mini",
                "o1-preview",
                "o3-mini",
            ]
            .iter()
            .any(|prefix| id.starts_with(prefix))
            || id.contains("oss");
        !blind
    }

    /// Grok 4 onwards, but not the coding models, and the older vision ones.
    fn grok_sees(id: &str) -> bool {
        id.contains("vision")
            || !(id.contains("code") || id.starts_with("grok-2") || id.starts_with("grok-3"))
    }

    /// Local servers say nothing about it: the names of the usual vision models do.
    fn open_sees(id: &str) -> bool {
        [
            "vision",
            "-vl",
            "llava",
            "pixtral",
            "gemma-3",
            "gemma3",
            "gemma-4",
            "gemma4",
            "minicpm-v",
        ]
        .iter()
        .any(|name| id.contains(name))
    }
}

#[cfg(test)]
#[path = "get_model_inputs_service_tests.rs"]
mod tests;
