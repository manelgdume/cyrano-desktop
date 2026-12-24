use super::*;
use crate::value_objects::ModelRef;

#[test]
fn each_family_takes_what_its_docs_say() {
    for (key, images, pdfs, videos) in [
        ("anthropic/claude-opus-5-5", true, true, false),
        ("openai/gpt-6-luna", true, true, false),
        ("openai/o3-mini", false, false, false),
        ("openai/gpt-4", false, false, false),
        ("google/gemini-2.5-pro", true, true, true),
        ("xai/grok-4", true, false, false),
        ("xai/grok-code-fast-1", false, false, false),
        ("xai/grok-2-vision", true, false, false),
        ("deepseek/deepseek-v4-pro", false, false, false),
        ("deepseek/deepseek-v4-flash", true, false, false),
        ("openrouter/anthropic/claude-opus-5-5", false, false, false),
        ("lmstudio/qwen2.5-vl-7b", true, false, false),
        ("lmstudio/qwen3-8b", false, false, false),
    ] {
        let inputs = GetModelInputsService::new()
            .execute(GetModelInputsServiceRequest {
                model: &ModelRef::parse(key).unwrap(),
            })
            .inputs;

        assert_eq!(
            (inputs.images, inputs.pdfs, inputs.videos),
            (images, pdfs, videos),
            "{key}"
        );
    }
}
