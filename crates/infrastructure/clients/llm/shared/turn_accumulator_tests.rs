use super::*;
use serde_json::json;
use std::sync::Mutex;
use std::time::Duration;

const SECOND: Duration = Duration::from_secs(1);

fn ignore(_: LlmEvent) {}

fn thinking_ms(turn: &LlmTurn) -> Option<u64> {
    match &turn.blocks[0] {
        Block::Thinking { duration_ms, .. } => *duration_ms,
        other => panic!("expected thinking first, got {other:?}"),
    }
}

#[test]
fn blocks_are_thinking_then_text_then_calls() {
    let mut turn = TurnAccumulator::new(&ignore);
    turn.add_call("a".into(), "read_file".into(), json!({"path": "x"}));
    turn.add_text("Hel");
    turn.add_thinking("hm");
    turn.add_text("lo");
    turn.add_call("b".into(), "bash".into(), json!({}));
    let blocks = turn.finish(StopReason::ToolUse).blocks;
    assert_eq!(blocks.len(), 4);
    assert!(matches!(&blocks[0], Block::Thinking { text, .. } if text == "hm"));
    assert!(matches!(&blocks[1], Block::Text { text } if text == "Hello"));
    assert!(matches!(&blocks[2], Block::ToolUse { id, input, .. } if id == "a" && input["path"] == "x"));
    assert!(matches!(&blocks[3], Block::ToolUse { id, .. } if id == "b"));
}

#[test]
fn an_empty_reply_has_no_blocks() {
    let mut turn = TurnAccumulator::new(&ignore);
    turn.add_thinking("");
    turn.add_text("");
    assert!(!turn.has_calls());
    assert!(turn.finish(StopReason::EndTurn).blocks.is_empty());
}

#[test]
fn reports_every_piece_but_the_empty_ones() {
    let events = Mutex::new(Vec::new());
    let record = |event: LlmEvent| events.lock().unwrap().push(event);
    let mut turn = TurnAccumulator::new(&record);
    turn.add_thinking("hm");
    turn.add_thinking("");
    turn.add_text("");
    turn.add_text("ok");
    turn.announce_call("a", "bash");
    turn.add_call("a".into(), "bash".into(), json!({}));
    let expected = [
        LlmEvent::ThinkingDelta("hm".into()),
        LlmEvent::TextDelta("ok".into()),
        LlmEvent::ToolUseStarted {
            id: "a".into(),
            name: "bash".into(),
        },
    ];
    assert_eq!(*events.lock().unwrap(), expected);
}

#[test]
fn the_first_text_ends_the_thinking() {
    let mut turn = TurnAccumulator::new(&ignore);
    turn.add_thinking("hm");
    turn.add_text("ok");
    let when_text_came = turn.timer.duration_ms();
    turn.timer.pass(SECOND);
    turn.add_text("!");
    assert_eq!(thinking_ms(&turn.finish(StopReason::EndTurn)), when_text_came);
}

#[test]
fn a_call_ends_the_thinking_too() {
    let mut turn = TurnAccumulator::new(&ignore);
    turn.add_thinking("hm");
    turn.announce_call("a", "bash");
    let when_call_came = turn.timer.duration_ms();
    turn.timer.pass(SECOND);
    turn.add_call("a".into(), "bash".into(), json!({}));
    assert_eq!(thinking_ms(&turn.finish(StopReason::ToolUse)), when_call_came);
}

#[test]
fn calls_without_an_id_are_numbered_by_position() {
    let mut turn = TurnAccumulator::new(&ignore);
    turn.add_call("given".into(), "bash".into(), json!({}));
    let id = turn.next_call_id();
    assert_eq!(id, "call_1");
    turn.add_call(id, "bash".into(), json!({}));
    assert_eq!(turn.next_call_id(), "call_2");
}
