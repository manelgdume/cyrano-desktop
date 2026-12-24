use super::*;
use crate::entities::ModelInfo;
use crate::value_objects::{ModelOptions, ModelRef};

fn model(key: &str, local: bool) -> ModelInfo {
    ModelInfo {
        model: ModelRef::parse(key).unwrap(),
        label: key.into(),
        context_window: 1000,
        local,
        options: ModelOptions::default(),
        inputs: None,
    }
}

fn pick(configured: Option<&str>, available: &[ModelInfo]) -> Option<String> {
    let configured = configured.map(|key| ModelRef::parse(key).unwrap());
    PickDefaultModelService::new()
        .execute(PickDefaultModelServiceRequest {
            configured: configured.as_ref(),
            available,
        })
        .model
        .map(|model| model.key())
}

#[test]
fn it_is_the_one_in_the_settings_or_else_the_best_available() {
    let available = [
        model("ollama/llama3", true),
        model("anthropic/claude-sonnet-5-5", false),
        model("anthropic/claude-opus-5-5", false),
    ];

    for (configured, expected) in [
        (None, "anthropic/claude-opus-5-5"),
        (Some("ollama/llama3"), "ollama/llama3"),
        (Some("openai/gone"), "anthropic/claude-opus-5-5"),
    ] {
        let picked = pick(configured, &available);

        assert_eq!(picked.as_deref(), Some(expected), "{configured:?}");
    }
}

#[test]
fn without_a_preferred_one_it_is_the_first() {
    let available = [model("ollama/llama3", true), model("openai/gpt-6-luna", false)];

    let picked = pick(None, &available);

    assert_eq!(picked.as_deref(), Some("ollama/llama3"));
}

#[test]
fn there_is_no_default_without_models() {
    assert_eq!(pick(None, &[]), None);
}
