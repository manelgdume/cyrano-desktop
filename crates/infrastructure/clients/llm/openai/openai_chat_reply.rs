use super::openai_chat_wire::{CallPiece, ChatEvent, Delta};
use crate::clients::llm::shared::{ToolInput, TurnAccumulator};
use cyrano_domain::entities::LlmTurn;
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::StopReason;
use std::collections::BTreeMap;

/// A chat completion while it streams in.
pub(super) struct OpenAiChatReply<'a> {
    turn: TurnAccumulator<'a>,
    /// By the index the server gives each one.
    calls: BTreeMap<u64, PartialCall>,
}

impl<'a> OpenAiChatReply<'a> {
    pub(super) fn new(on_event: LlmEventFn<'a>) -> Self {
        Self {
            turn: TurnAccumulator::new(on_event),
            calls: BTreeMap::new(),
        }
    }

    pub(super) fn read(&mut self, event: ChatEvent) {
        if !event.model.is_empty() {
            self.turn.served_by = Some(event.model.0);
        }
        if let Some(usage) = &*event.usage {
            self.turn.usage = usage.into();
            self.turn.reported_cost = usage.reported_cost();
        }
        let Some(choice) = event.choices.first() else {
            return;
        };
        self.read_delta(&choice.delta);
        if let Some(reason) = &*choice.finish_reason {
            self.turn.finish_reason = Some(reason.clone());
        }
    }

    fn read_delta(&mut self, delta: &Delta) {
        let reasoning = delta.reasoning_content.as_deref().or(delta.reasoning.as_deref());
        self.turn.add_thinking(reasoning.unwrap_or_default());
        self.turn.add_text(&delta.content);
        for piece in delta.tool_calls.iter() {
            self.read_call(piece);
        }
    }

    /// Joins one piece of a tool call to what came before it. A call keeps the id it is
    /// announced with: the server's, or one of ours when it gave none by then.
    fn read_call(&mut self, piece: &CallPiece) {
        let index = piece.index.unwrap_or(self.calls.len() as u64);
        let call = self.calls.entry(index).or_default();
        if let Some(id) = piece.id.as_ref().filter(|_| call.id.is_empty()) {
            call.id = id.clone();
        }
        let named = piece.function.name.as_ref().filter(|name| !name.is_empty());
        if let Some(name) = named.filter(|_| call.name.is_empty()) {
            call.name = name.clone();
            call.ensure_id(index);
            self.turn.announce_call(&call.id, &call.name);
        }
        call.arguments.push_str(&piece.function.arguments);
    }

    pub(super) fn finish(mut self) -> LlmTurn {
        for (index, mut call) in self.calls {
            call.ensure_id(index);
            let input = ToolInput::from_arguments(&call.arguments);
            self.turn.add_call(call.id, call.name, input);
        }
        let stop = Self::stop_reason(self.turn.finish_reason.as_deref(), self.turn.has_calls());
        self.turn.finish(stop)
    }

    fn stop_reason(finish_reason: Option<&str>, has_calls: bool) -> StopReason {
        match finish_reason {
            Some("tool_calls") | Some("function_call") => StopReason::ToolUse,
            _ if has_calls => StopReason::ToolUse,
            Some("length") => StopReason::MaxTokens,
            Some("content_filter") => StopReason::Refusal(None),
            Some("stop") | None => StopReason::EndTurn,
            Some(other) => StopReason::Other(other.into()),
        }
    }
}

/// A tool call as far as it has streamed in.
#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    arguments: String,
}

impl PartialCall {
    fn ensure_id(&mut self, index: u64) {
        if self.id.is_empty() {
            self.id = format!("call_{index}");
        }
    }
}

#[cfg(test)]
#[path = "openai_chat_reply_tests.rs"]
mod tests;
