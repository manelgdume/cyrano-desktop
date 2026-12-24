use super::*;
use cyrano_domain::entities::BilledCall;
use cyrano_domain::value_objects::{Block, Cost, LlmEvent, Usage};
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::sync::Mutex;

/// The calls announced while the events are read, as (id, name), and the finished turn.
fn read_events(events: &[Value]) -> (Vec<(String, String)>, LlmTurn) {
    let announced = Mutex::new(Vec::new());
    let record = |event: LlmEvent| {
        if let LlmEvent::ToolUseStarted { id, name } = event {
            announced.lock().unwrap().push((id, name));
        }
    };
    let mut reply = OpenAiChatReply::new(&record);
    for event in events {
        reply.read(Lenient::read(event));
    }
    let turn = reply.finish();
    (announced.into_inner().unwrap(), turn)
}

fn call_event(call: Value) -> Value {
    json!({"choices": [{"delta": {"tool_calls": [call]}}]})
}

#[test]
fn a_call_ends_with_the_id_it_was_announced_with() {
    let (announced, turn) = read_events(&[
        call_event(json!({"index": 0, "function": {"name": "bash", "arguments": "{\"command\":"}})),
        // Too late, and blank as some servers repeat it: neither replaces an id.
        call_event(json!({"index": 0, "id": "late", "function": {"name": "", "arguments": "\"ls\"}"}})),
        call_event(json!({"index": 1, "id": "given", "function": {"name": "glob"}})),
        call_event(json!({"index": 1, "id": "", "function": {"arguments": "{}"}})),
    ]);

    let calls: Vec<(String, String)> = turn
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::ToolUse { id, name, .. } => Some((id.clone(), name.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        calls,
        [("call_0".into(), "bash".into()), ("given".into(), "glob".into())]
    );
    assert_eq!(announced, calls);
    assert!(matches!(&turn.blocks[0], Block::ToolUse { input, .. } if input["command"] == "ls"));
}

/// The only call of a reply to 100 tokens that took 5, with what else the server says of its usage.
fn billed(usage: &Value) -> BilledCall {
    let mut event = json!({"model": "m", "usage": {"prompt_tokens": 100, "completion_tokens": 5}});
    let said = usage.as_object().unwrap().clone();
    event["usage"].as_object_mut().unwrap().extend(said);

    let (_, turn) = read_events(&[event]);

    let [call] = turn.calls.as_slice() else {
        panic!("{:?}", turn.calls)
    };
    assert_eq!((turn.usage, call.served_by.as_deref()), (call.usage, Some("m")));
    call.clone()
}

/// With the input, read and written tokens.
#[test]
fn a_cached_token_is_counted_once_whatever_the_server_calls_it() {
    for (server, usage, input, read, written) in [
        ("a plain one", json!({}), 100, 0, 0),
        (
            "OpenRouter",
            json!({"prompt_tokens_details": {"cached_tokens": 60, "cache_write_tokens": 30}}),
            10,
            60,
            30,
        ),
        ("DeepSeek", json!({"prompt_cache_hit_tokens": 60}), 40, 60, 0),
    ] {
        let expected = Usage {
            input_tokens: input,
            output_tokens: 5,
            cache_read_tokens: read,
            cache_write_tokens: written,
        };
        assert_eq!(billed(&usage).usage, expected, "{server}");
    }
}

/// With the user's own key, OpenRouter only charges its fee.
#[test]
fn a_reported_cost_is_all_that_the_call_costs() {
    for (usage, dollars) in [
        (json!({}), None),
        (json!({"cost": 0.25}), Some(0.25)),
        (json!({"cost": 0}), Some(0.0)),
        (json!({"cost": 0.25, "is_byok": true}), None),
        (
            json!({"cost": 0.25, "is_byok": true, "cost_details": {"upstream_inference_cost": 0.5}}),
            Some(0.75),
        ),
    ] {
        let cost = billed(&usage).reported_cost;

        assert_eq!(cost.map(Cost::dollars), dollars, "{usage}");
    }
}
