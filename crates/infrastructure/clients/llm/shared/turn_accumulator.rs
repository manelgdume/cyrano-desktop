//! What a streamed reply adds up to, for the clients whose APIs send bare deltas.

use super::thinking_timer::ThinkingTimer;
use cyrano_domain::entities::{BilledCall, LlmTurn};
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{Block, Cost, LlmEvent, StopReason, Usage};
use serde_json::Value;

/// Reports each piece of a reply as it arrives and joins them all into the finished turn:
/// thinking first, then the text, then the tool calls. Clients read their wire format and
/// decide what it means (call ids, why the reply stopped).
pub(crate) struct TurnAccumulator<'a> {
    on_event: LlmEventFn<'a>,
    timer: ThinkingTimer,
    thinking: String,
    text: String,
    calls: Vec<Block>,
    /// Why the reply finished, in the provider's words.
    pub(crate) finish_reason: Option<String>,
    pub(crate) usage: Usage,
    /// What the provider says it cost, if it does.
    pub(crate) reported_cost: Option<Cost>,
    pub(crate) served_by: Option<String>,
}

impl<'a> TurnAccumulator<'a> {
    /// Create it when the reply starts: thinking is timed from here.
    pub(crate) fn new(on_event: LlmEventFn<'a>) -> Self {
        Self {
            on_event,
            timer: ThinkingTimer::start(),
            thinking: String::new(),
            text: String::new(),
            calls: Vec::new(),
            finish_reason: None,
            usage: Usage::default(),
            reported_cost: None,
            served_by: None,
        }
    }

    pub(crate) fn add_thinking(&mut self, delta: &str) {
        if delta.is_empty() {
            return;
        }
        self.timer.think();
        self.thinking.push_str(delta);
        (self.on_event)(LlmEvent::ThinkingDelta(delta.to_string()));
    }

    /// The first text ends the thinking.
    pub(crate) fn add_text(&mut self, delta: &str) {
        if delta.is_empty() {
            return;
        }
        self.timer.end();
        self.text.push_str(delta);
        (self.on_event)(LlmEvent::TextDelta(delta.to_string()));
    }

    /// Reports a call the model started, which ends the thinking too. Its input comes with
    /// [`Self::add_call`].
    pub(crate) fn announce_call(&mut self, id: &str, name: &str) {
        self.timer.end();
        (self.on_event)(LlmEvent::ToolUseStarted {
            id: id.to_string(),
            name: name.to_string(),
        });
    }

    /// Adds a complete call. Calls stay in the order they are added.
    pub(crate) fn add_call(&mut self, id: String, name: String, input: Value) {
        self.calls.push(Block::ToolUse { id, name, input });
    }

    pub(crate) fn call_count(&self) -> usize {
        self.calls.len()
    }

    pub(crate) fn has_calls(&self) -> bool {
        !self.calls.is_empty()
    }

    /// An id for the next call, for servers that give none.
    pub(crate) fn next_call_id(&self) -> String {
        format!("call_{}", self.call_count())
    }

    /// The finished turn, without provider state.
    pub(crate) fn finish(self, stop: StopReason) -> LlmTurn {
        let mut blocks = Vec::new();
        if !self.thinking.is_empty() {
            blocks.push(Block::Thinking {
                text: self.thinking,
                duration_ms: self.timer.duration_ms(),
            });
        }
        if !self.text.is_empty() {
            blocks.push(Block::Text { text: self.text });
        }
        blocks.extend(self.calls);
        LlmTurn {
            blocks,
            stop,
            usage: self.usage,
            calls: vec![BilledCall {
                served_by: self.served_by.clone(),
                usage: self.usage,
                fast: false,
                reported_cost: self.reported_cost,
            }],
            served_by: self.served_by,
            provider_state: None,
        }
    }
}

#[cfg(test)]
#[path = "turn_accumulator_tests.rs"]
mod tests;
