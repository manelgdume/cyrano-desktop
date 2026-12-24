use super::*;

#[test]
fn knows_reasoning_models() {
    for (model, expected) in [
        ("gpt-6-luna", true),
        ("gpt-5.4-mini", true),
        ("o3", true),
        ("gpt-5-codex", true),
        ("gpt-4.1", false),
        ("gpt-4o-mini", false),
        ("gpt-5-chat-latest", false),
    ] {
        assert_eq!(OpenAiModel::is_reasoning(model), expected, "{model}");
    }
}

#[test]
fn names_models_by_their_id() {
    for (model, expected) in [
        ("gpt-5.5", "GPT-5.5"),
        ("gpt-5.4-mini", "GPT-5.4 Mini"),
        ("gpt-4o-mini", "GPT-4o Mini"),
        ("gpt-6-luna", "GPT-6 Luna"),
        ("gpt-5.5-2026-04-23", "GPT-5.5 2026-04-23"),
        ("gpt-4-0613", "GPT-4 0613"),
        ("grok-4.5", "Grok 4.5"),
        ("grok-4-1-fast", "Grok 4.1 Fast"),
        ("grok-4-0709", "Grok 4 0709"),
        ("deepseek-v4-pro", "DeepSeek V4 Pro"),
        ("deepseek-chat", "DeepSeek Chat"),
        ("codex-mini-latest", "Codex Mini Latest"),
        ("o3-mini", "o3-mini"),
        ("o3", "o3"),
        ("my-codex", "my-codex"),
    ] {
        assert_eq!(OpenAiModel::name(model), expected);
    }
}
