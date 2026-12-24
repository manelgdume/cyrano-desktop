use super::*;
use serde_json::{json, Value};

/// A message with these blocks and iterations, whose own usage is the last attempt's.
fn message(content: Value, iterations: Value, stop: Value) -> BetaMessage {
    let mut message = json!({
        "id": "msg_1",
        "type": "message",
        "role": "assistant",
        "model": "claude-opus-5",
        "content": content,
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {
            "input_tokens": 10,
            "output_tokens": 0,
            "cache_read_input_tokens": 30,
            "cache_creation_input_tokens": 20,
            "speed": "fast",
            "iterations": iterations,
        }
    });
    if let Value::Object(stop) = stop {
        message.as_object_mut().unwrap().extend(stop);
    }
    serde_json::from_value(message).unwrap()
}

fn iteration(kind: &str, model: Value, input: u64, output: u64) -> Value {
    json!({
        "type": kind, "model": model, "input_tokens": input, "output_tokens": output,
        "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0, "cache_creation": null,
    })
}

/// The model and the input tokens of each call.
fn billed(message: &BetaMessage) -> Vec<(String, u64)> {
    AnthropicBilling::calls(message)
        .into_iter()
        .map(|call| (call.served_by.unwrap(), call.usage.input_tokens))
        .collect()
}

#[test]
fn a_plain_reply_is_one_call_with_its_cache_apart() {
    let message = message(json!([]), Value::Null, Value::Null);

    let expected = BilledCall {
        served_by: Some("claude-opus-5".into()),
        usage: Usage {
            input_tokens: 10,
            output_tokens: 0,
            cache_read_tokens: 30,
            cache_write_tokens: 20,
        },
        fast: true,
        reported_cost: None,
    };
    assert_eq!(AnthropicBilling::calls(&message), [expected]);
}

#[test]
fn compacting_the_context_is_billed_beside_the_reply() {
    let iterations = json!([
        iteration("compaction", Value::Null, 900, 50),
        iteration("message", json!("claude-opus-5"), 10, 5),
    ]);

    let calls = billed(&message(json!([]), iterations, Value::Null));

    assert_eq!(
        calls,
        [("claude-opus-5".into(), 900), ("claude-opus-5".into(), 10)]
    );
}

#[test]
fn a_model_that_declined_is_billed_by_what_it_wrote_and_why() {
    for (category, written, is_billed) in [
        (json!("cyber"), 0, false),
        (Value::Null, 0, false),
        (json!("bio"), 0, true),
        (json!("cyber"), 7, true),
    ] {
        let fallback = json!([{
            "type": "fallback", "from": {"model": "claude-fable-5"}, "to": {"model": "claude-opus-5"},
            "trigger": {"type": "refusal", "category": category},
        }]);
        let iterations = json!([
            iteration("message", json!("claude-fable-5"), 40, written),
            iteration("fallback_message", json!("claude-opus-5"), 10, 5),
        ]);

        let calls = billed(&message(fallback, iterations, Value::Null));

        let mut expected = vec![("claude-opus-5".to_string(), 10)];
        if is_billed {
            expected.insert(0, ("claude-fable-5".into(), 40));
        }
        assert_eq!(calls, expected, "{category} after {written} tokens");
    }
}

#[test]
fn a_reply_that_ends_declined_follows_the_same_rule() {
    for (category, calls) in [("cyber", 0), ("frontier_llm", 1)] {
        let stop = json!({
            "stop_reason": "refusal",
            "stop_details": {"type": "refusal", "category": category, "explanation": null},
        });

        let message = message(json!([]), Value::Null, stop);

        assert_eq!(billed(&message).len(), calls, "{category}");
    }
}
