use super::ollama_wire::{ChatLine, ToolCall};
use crate::clients::llm::shared::{ToolInput, TurnAccumulator};
use cyrano_domain::entities::LlmTurn;
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{StopReason, Usage};
use serde_json::{json, Value};

/// An Ollama reply while it streams in.
pub(super) struct OllamaReply<'a> {
    turn: TurnAccumulator<'a>,
}

impl<'a> OllamaReply<'a> {
    pub(super) fn new(on_event: LlmEventFn<'a>) -> Self {
        Self {
            turn: TurnAccumulator::new(on_event),
        }
    }

    /// Adds one streamed line to the self.turn.
    pub(super) fn read(&mut self, line: ChatLine) {
        self.turn.add_thinking(&line.message.thinking);
        self.turn.add_text(&line.message.content);
        for call in line.message.tool_calls.iter() {
            self.read_call(call);
        }
        if *line.done {
            self.turn.usage = Usage::from_prompt(
                *line.prompt_eval_count,
                *line.prompt_eval_cached_count,
                0,
                *line.eval_count,
            );
            self.turn.finish_reason = line.done_reason.0;
        }
    }

    /// Ollama sends each call whole, with its arguments as an object.
    fn read_call(&mut self, call: &ToolCall) {
        let id = if call.id.is_empty() {
            self.turn.next_call_id()
        } else {
            call.id.to_string()
        };
        let name = call.function.name.to_string();
        let input = match &call.function.arguments {
            Value::Null => json!({}),
            Value::String(text) => ToolInput::from_arguments(text),
            other => other.clone(),
        };
        self.turn.announce_call(&id, &name);
        self.turn.add_call(id, name, input);
    }

    /// The turn, which `model` wrote.
    pub(super) fn finish(mut self, model: String) -> LlmTurn {
        self.turn.served_by = Some(model);
        let stop = Self::stop_reason(self.turn.finish_reason.as_deref(), self.turn.has_calls());
        self.turn.finish(stop)
    }

    fn stop_reason(done_reason: Option<&str>, has_calls: bool) -> StopReason {
        match done_reason {
            _ if has_calls => StopReason::ToolUse,
            Some("length") => StopReason::MaxTokens,
            Some("stop") | None => StopReason::EndTurn,
            Some(other) => StopReason::Other(other.into()),
        }
    }
}

#[cfg(test)]
#[path = "ollama_reply_tests.rs"]
mod tests;
