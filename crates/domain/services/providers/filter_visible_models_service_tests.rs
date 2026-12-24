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

/// The keys of the ones shown.
fn visible(models: &[ModelInfo], hidden: &[String]) -> Vec<String> {
    let service = FilterVisibleModelsService::new();
    let response = service.execute(FilterVisibleModelsServiceRequest { models, hidden });
    response.models.iter().map(|info| info.model.key()).collect()
}

#[test]
fn a_hidden_model_is_not_shown() {
    let models = [model("anthropic/a", false), model("xai/b", false)];

    let visible = visible(&models, &["xai/b".into()]);

    assert_eq!(visible, ["anthropic/a"]);
}

#[test]
fn a_model_listed_twice_is_shown_once() {
    let models = [model("anthropic/a", false), model("anthropic/a", false)];

    let visible = visible(&models, &[]);

    assert_eq!(visible, ["anthropic/a"]);
}

#[test]
fn local_models_go_last_and_the_rest_keep_their_order() {
    let models = [
        model("ollama/llama3", true),
        model("xai/b", false),
        model("anthropic/a", false),
    ];

    let visible = visible(&models, &[]);

    assert_eq!(visible, ["xai/b", "anthropic/a", "ollama/llama3"]);
}
