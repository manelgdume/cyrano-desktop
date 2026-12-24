use super::*;

const EVERYTHING: OpenAiReasoning = OpenAiReasoning {
    effort: Some("max"),
    summary: true,
    priority: true,
    compact_at: Some(200_000),
};

#[test]
fn relaxes_rejected_reasoning_step_by_step() {
    let mut reasoning = EVERYTHING;
    for (error, effort, summary, priority, compact_at) in [
        (
            "HTTP 400: Unsupported value: 'priority' for service_tier",
            Some("max"),
            true,
            false,
            Some(200_000),
        ),
        (
            "HTTP 400: context_management is not supported for this model",
            Some("max"),
            true,
            false,
            None,
        ),
        (
            "HTTP 400: Unsupported value: 'max' for reasoning.effort",
            Some("xhigh"),
            true,
            false,
            None,
        ),
        (
            "HTTP 400: organization must be verified to generate reasoning summaries",
            Some("xhigh"),
            false,
            false,
            None,
        ),
        (
            "reasoning.effort xhigh not supported",
            Some("high"),
            false,
            false,
            None,
        ),
        ("reasoning.effort high not supported", None, false, false, None),
    ] {
        reasoning = reasoning.relax(error).expect(error);
        let expected = OpenAiReasoning {
            effort,
            summary,
            priority,
            compact_at,
        };
        assert_eq!(reasoning, expected, "{error}");
    }
}

#[test]
fn nothing_is_left_to_relax_once_all_is_off() {
    let all_off = OpenAiReasoning {
        effort: None,
        summary: false,
        priority: false,
        compact_at: None,
    };
    assert_eq!(all_off.relax("reasoning still rejected"), None);
}

#[test]
fn an_error_about_something_else_relaxes_nothing() {
    assert_eq!(EVERYTHING.relax("invalid api key"), None);
}
