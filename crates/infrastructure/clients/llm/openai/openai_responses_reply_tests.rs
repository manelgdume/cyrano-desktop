use super::*;
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::value_objects::{Block, Cost, Usage};
use serde_json::json;

const PROVIDER_ID: &str = ProviderSpec::OPENAI;

fn to_turn(output: Vec<Value>, response: Value) -> LlmTurn {
    OpenAiResponsesReply::to_turn(PROVIDER_ID, output, Lenient::read(&response), None)
}

#[test]
fn turns_output_items_into_blocks() {
    let output = vec![
        json!({"type": "reasoning", "id": "rs", "summary": [{"type": "summary_text", "text": "Plan"}]}),
        json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "Reading"}]}),
        json!({"type": "function_call", "call_id": "c1", "name": "read_file", "arguments": "{\"path\":\"a\"}"}),
    ];

    let turn = to_turn(
        output,
        json!({
            "model": "gpt-6-luna",
            "status": "completed",
            "usage": {"input_tokens": 10, "output_tokens": 5, "input_tokens_details": {"cached_tokens": 4}}
        }),
    );

    assert_eq!(turn.stop, StopReason::ToolUse);
    assert_eq!(turn.blocks.len(), 3);
    assert!(matches!(&turn.blocks[2], Block::ToolUse { id, .. } if id == "c1"));
    assert_eq!(turn.usage.cache_read_tokens, 4);
    assert_eq!(turn.served_by.as_deref(), Some("gpt-6-luna"));
    assert!(turn.provider_state.is_some());
}

#[test]
fn a_reply_that_was_cut_or_refused_says_so() {
    let cut = to_turn(
        vec![],
        json!({"status": "incomplete", "incomplete_details": {"reason": "max_output_tokens"}}),
    );
    let refused = to_turn(
        vec![json!({"type": "message", "content": [{"type": "refusal", "refusal": "No."}]})],
        json!({"status": "completed"}),
    );

    assert_eq!(cut.stop, StopReason::MaxTokens);
    assert_eq!(refused.stop, StopReason::Refusal(Some("No.".into())));
}

#[test]
fn a_reply_is_billed_by_the_tier_that_served_it() {
    for (tier, fast) in [
        (json!("priority"), true),
        (json!("default"), false),
        (json!(null), false),
    ] {
        let usage = json!({
            "input_tokens": 12000, "output_tokens": 5,
            "input_tokens_details": {"cached_tokens": 4000, "cache_write_tokens": 7000},
        });

        let turn = to_turn(
            vec![],
            json!({"model": "gpt-6-sol", "usage": usage, "service_tier": tier}),
        );

        let expected = BilledCall {
            served_by: Some("gpt-6-sol".into()),
            usage: Usage::from_prompt(12_000, 4_000, 7_000, 5),
            fast,
            reported_cost: None,
        };
        assert_eq!(turn.usage.input_tokens, 1_000, "{tier}");
        assert_eq!(turn.calls, [expected], "{tier}");
    }
}

/// Ten billion of its ticks are a dollar.
#[test]
fn xai_says_what_it_charged() {
    let usage = json!({"input_tokens": 1, "output_tokens": 1, "cost_in_usd_ticks": 25_000_000});

    let turn = to_turn(vec![], json!({"usage": usage}));

    assert_eq!(turn.calls[0].reported_cost, Cost::from_dollars(0.0025));
}
