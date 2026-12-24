use super::*;
use crate::value_objects::ModelRef;

const LOW_TO_HIGH: &[Effort] = &[Effort::Low, Effort::Medium, Effort::High];
const LOW_TO_XHIGH: &[Effort] = &[Effort::Low, Effort::Medium, Effort::High, Effort::XHigh];
const LOW_TO_MAX: &[Effort] = &Effort::SHARED;
const OFF_TO_HIGH: &[Effort] = &[Effort::Off, Effort::Low, Effort::Medium, Effort::High];
const OFF_TO_XHIGH: &[Effort] = &[
    Effort::Off,
    Effort::Low,
    Effort::Medium,
    Effort::High,
    Effort::XHigh,
];
const OFF_TO_MAX: &[Effort] = &[
    Effort::Off,
    Effort::Low,
    Effort::Medium,
    Effort::High,
    Effort::XHigh,
    Effort::Max,
];

fn options(key: &str) -> ModelOptions {
    let service = GetModelOptionsService::new();
    let request = GetModelOptionsServiceRequest {
        model: &ModelRef::parse(key).unwrap(),
    };
    service.execute(request).options
}

/// Each model with the efforts it should offer.
fn check_efforts(cases: &[(&str, &[Effort])]) {
    for (key, expected) in cases {
        let options = options(key);

        assert_eq!(options.efforts, *expected, "{key}");
    }
}

#[test]
fn claude_efforts_follow_the_docs() {
    let without_xhigh = [
        Effort::Off,
        Effort::Low,
        Effort::Medium,
        Effort::High,
        Effort::Max,
    ];
    check_efforts(&[
        ("anthropic/claude-opus-5-5", LOW_TO_MAX),
        ("anthropic/claude-fable-5-2", LOW_TO_MAX),
        ("anthropic/claude-sonnet-5-5", OFF_TO_MAX),
        ("anthropic/claude-opus-4-6", &without_xhigh),
        ("anthropic/claude-haiku-4-5-20251001", &[]),
        ("anthropic/claude-3-opus", &[]),
    ]);
}

#[test]
fn openai_efforts_follow_the_docs() {
    check_efforts(&[
        ("openai/gpt-6.3-astra", LOW_TO_MAX),
        ("openai/gpt-6-luna", OFF_TO_MAX),
        ("openai/gpt-5.5", OFF_TO_XHIGH),
        ("openai/gpt-5.1", LOW_TO_HIGH),
        ("openai/o3", LOW_TO_HIGH),
    ]);
}

#[test]
fn gemini_efforts_follow_the_docs() {
    let from_minimal = [
        Effort::Minimal,
        Effort::Low,
        Effort::Medium,
        Effort::High,
        Effort::XHigh,
    ];
    check_efforts(&[
        ("google/gemini-helium", &from_minimal),
        ("google/gemini-4-carbon", LOW_TO_HIGH),
        ("google/gemini-4-neon", LOW_TO_XHIGH),
        ("google/gemini-3.8-flash", LOW_TO_HIGH),
        ("google/gemini-3.1-pro-preview", LOW_TO_HIGH),
        ("google/gemini-3.6-flash", &from_minimal[..4]),
        ("google/gemini-2.5-pro", LOW_TO_HIGH),
        ("google/gemini-2.5-flash-lite", OFF_TO_HIGH),
        ("google/gemini-5-flash", LOW_TO_HIGH),
    ]);
}

#[test]
fn grok_deepseek_and_local_efforts_follow_the_docs() {
    let of_deepseek = [Effort::Off, Effort::Low, Effort::High, Effort::Max];
    check_efforts(&[
        ("xai/grok-4.7", LOW_TO_XHIGH),
        ("xai/grok-4.5", LOW_TO_HIGH),
        ("xai/grok-4.3", OFF_TO_HIGH),
        ("deepseek/deepseek-flash", &of_deepseek),
        ("ollama/gpt-oss:20b", LOW_TO_HIGH),
    ]);
}

#[test]
fn only_some_models_have_a_fast_mode() {
    for (key, expected) in [
        ("anthropic/claude-opus-5-5", true),
        ("anthropic/claude-opus-5-5-20261101", true),
        ("anthropic/claude-sonnet-5-5", false),
        ("openai/gpt-6.3-astra", true),
        ("openai/gpt-5.5", false),
        ("google/gemini-3.6-flash", false),
    ] {
        let options = options(key);

        assert_eq!(options.fast, expected, "{key}");
    }
}

#[test]
fn compaction_is_offered_up_to_the_size_of_the_window() {
    let of_a_big_window: &[u64] = &[100_000, 200_000, 400_000, 800_000];
    for (key, expected) in [
        ("anthropic/claude-opus-5-5", of_a_big_window),
        ("anthropic/claude-haiku-4-5-20251001", &[100_000, 150_000]),
        ("openai/gpt-6.3-astra", of_a_big_window),
        ("openai/gpt-5.5", of_a_big_window),
        ("openai/gpt-5.4-mini", &[]),
    ] {
        let options = options(key);

        assert_eq!(options.compaction, expected, "{key}");
    }
}

#[test]
fn models_with_nothing_to_choose_have_the_default_options() {
    for key in [
        "openai/gpt-4.1",
        "openai/gpt-5-chat-latest",
        "openai/gpt-5.5-pro-2026-04-23",
        "google/gemini-2.0-flash",
        "xai/grok-4.20-0309-reasoning",
        "ollama/qwen3:8b",
        "openrouter/openai/o4-mini",
    ] {
        let options = options(key);

        assert_eq!(options, ModelOptions::default(), "{key}");
    }
}
