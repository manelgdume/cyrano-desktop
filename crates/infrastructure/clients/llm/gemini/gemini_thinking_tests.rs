use super::*;

#[test]
fn thinking_follows_the_effort_as_a_level_or_a_budget() {
    for (model, effort, expected) in [
        ("gemini-3.6-flash", Effort::Max, GeminiThinking::Level("XHIGH")),
        ("gemini-2.5-pro", Effort::Low, GeminiThinking::Budget(1024)),
    ] {
        assert_eq!(GeminiThinking::for_model(model, effort), expected, "{model}");
    }
    assert_eq!(GeminiThinking::Default.config(), json!({"includeThoughts": true}));
}

#[test]
fn thinking_that_is_rejected_steps_back() {
    for (rejected, next) in [
        (
            GeminiThinking::Level("XHIGH"),
            Some(GeminiThinking::Level("HIGH")),
        ),
        (GeminiThinking::Level("MEDIUM"), Some(GeminiThinking::Default)),
        (GeminiThinking::Default, Some(GeminiThinking::Off)),
        (GeminiThinking::Off, None),
    ] {
        let name = format!("{rejected:?}");
        assert_eq!(rejected.relax(), next, "{name}");
    }
}
