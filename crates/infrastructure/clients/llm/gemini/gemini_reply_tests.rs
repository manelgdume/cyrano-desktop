use super::*;
use cyrano_domain::value_objects::Usage;

#[test]
fn joins_only_unsigned_text_parts() {
    let mut parts = Vec::new();

    for part in [
        json!({"text": "Thinking ", "thought": true}),
        json!({"text": "more", "thought": true}),
        json!({"text": "Hel"}),
        json!({"text": "lo"}),
        json!({"text": "", "thoughtSignature": "sig"}),
        json!({"text": " there"}),
        json!({"text": ""}),
    ] {
        GeminiReply::push_part(&mut parts, &part);
    }

    assert_eq!(
        Value::Array(parts),
        json!([
            {"text": "Thinking more", "thought": true},
            {"text": "Hello"},
            {"text": "", "thoughtSignature": "sig"},
            {"text": " there"}
        ])
    );
}

#[test]
fn a_turn_with_calls_stops_for_them_whatever_gemini_says() {
    for (reason, has_calls, expected) in [
        ("STOP", true, StopReason::ToolUse),
        ("MAX_TOKENS", false, StopReason::MaxTokens),
    ] {
        assert_eq!(
            GeminiReply::stop_reason(Some(reason), has_calls),
            expected,
            "{reason}"
        );
    }
}

/// A prompt it blocks is billed too.
#[test]
fn what_gemini_read_from_the_cache_is_counted_once() {
    for (what, blocked) in [
        ("answered", json!({})),
        ("blocked", json!({"blockReason": "SAFETY"})),
    ] {
        let event = json!({
            "promptFeedback": blocked,
            "modelVersion": "gemini-3.8-flash",
            "usageMetadata": {
                "promptTokenCount": 100, "toolUsePromptTokenCount": 10, "cachedContentTokenCount": 60,
                "candidatesTokenCount": 5, "thoughtsTokenCount": 7,
            },
        });
        let mut reply = GeminiReply::new(&|_| {});

        reply.read(Lenient::read(&event));
        let turn = reply.finish();

        let usage = Usage {
            input_tokens: 50,
            output_tokens: 12,
            cache_read_tokens: 60,
            cache_write_tokens: 0,
        };
        let billed: Vec<_> = turn
            .calls
            .iter()
            .map(|call| (call.served_by.as_deref(), call.usage))
            .collect();
        assert_eq!(turn.usage, usage, "{what}");
        assert_eq!(billed, [(Some("gemini-3.8-flash"), usage)], "{what}");
    }
}
