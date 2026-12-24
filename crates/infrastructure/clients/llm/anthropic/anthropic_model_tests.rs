use super::*;

#[test]
fn models_from_4_6_on_think_as_much_as_they_need() {
    for (model, expected) in [
        ("claude-opus-5-5", true),
        ("claude-sonnet-4-6", true),
        ("claude-opus-4-8", true),
        ("claude-haiku-4-5", false),
        ("claude-opus-4-5-20251101", false),
        ("claude-sonnet-4-20250514", false),
        ("claude-3-7-sonnet-20250219", false),
    ] {
        assert_eq!(
            AnthropicModel::new(model).thinks_adaptively(),
            expected,
            "{model}"
        );
    }
}

#[test]
fn some_models_can_fall_back_to_another() {
    for (model, expected) in [
        ("claude-opus-5-5", true),
        ("claude-fable-5", true),
        ("claude-mythos-5-2", true),
        ("claude-haiku-5-5", false),
        ("claude-mythos-5", false),
    ] {
        assert_eq!(AnthropicModel::new(model).has_fallbacks(), expected, "{model}");
    }
}

#[test]
fn extra_high_effort_is_high_where_there_is_none() {
    assert!(matches!(
        AnthropicModel::new("claude-sonnet-4-6").effort(Effort::XHigh),
        BetaEffortLevel::High
    ));
    assert!(matches!(
        AnthropicModel::new("claude-opus-4-7").effort(Effort::XHigh),
        BetaEffortLevel::XHigh
    ));
}
