use super::*;
use serde_json::json;

#[test]
fn keeps_text_and_drops_declined_thinking_before_a_fallback() {
    let message: BetaMessage = serde_json::from_value(json!({
        "id": "msg_1",
        "type": "message",
        "role": "assistant",
        "model": "claude-opus-5",
        "content": [
            {"type": "thinking", "thinking": "a", "signature": "s"},
            {"type": "text", "text": "Partial "},
            {"type": "tool_use", "id": "t0", "name": "grep", "input": {}},
            {"type": "fallback", "from": {"model": "claude-fable-5"}, "to": {"model": "claude-opus-5"},
             "trigger": {"type": "refusal", "category": "cyber"}},
            {"type": "thinking", "thinking": "b", "signature": "s"},
            {"type": "text", "text": ""},
            {"type": "text", "text": "answer"}
        ],
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    }))
    .unwrap();

    let (message, durations) = AnthropicReply::clean(message, HashMap::from([(0, 5), (4, 9)]));

    let kinds: Vec<&str> = message
        .content
        .iter()
        .map(|block| match block {
            BetaContentBlock::Text(_) => "text",
            BetaContentBlock::Thinking(_) => "thinking",
            BetaContentBlock::Fallback(_) => "fallback",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["text", "fallback", "thinking", "text"]);
    assert_eq!(durations, HashMap::from([(2, 9)]));
}
