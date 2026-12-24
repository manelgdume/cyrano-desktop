use super::*;

#[test]
fn the_window_is_the_models_own_capped_but_never_below_what_the_server_serves() {
    for (trained, served, window) in [
        (131_072, 4_096, 32_768),
        (8_192, 4_096, 8_192),
        (131_072, 65_536, 65_536),
    ] {
        let shape = OllamaModel::read(&json!({
            "model_info": { "gemma4.context_length": trained, "general.architecture": "gemma4" },
            "serving_context_length": served,
        }));
        assert_eq!(shape.window, window, "trained {trained}, served {served}");
    }
}

#[test]
fn a_model_says_whether_it_writes_and_thinks() {
    let chat = OllamaModel::read(&json!({ "capabilities": ["completion", "tools", "thinking"] }));
    let embedding = OllamaModel::read(&json!({ "capabilities": ["embedding"] }));

    assert!(chat.generates_text && chat.thinks);
    assert!(!embedding.generates_text);
    assert_eq!(embedding.window, 8_192);
}

#[test]
fn gpt_oss_takes_a_level_and_other_models_on_or_off() {
    for (model, effort, expected) in [
        ("gpt-oss:20b", Effort::Medium, json!("medium")),
        ("qwen3:8b", Effort::Off, json!(false)),
        ("qwen3:8b", Effort::High, json!(true)),
    ] {
        assert_eq!(OllamaModel::think(model, effort), expected, "{model} {effort:?}");
    }
}
