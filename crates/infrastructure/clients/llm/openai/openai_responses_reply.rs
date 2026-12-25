use super::openai_responses_wire::{OutputItem, ResponseObject, ResponsesEvent};
use crate::clients::llm::shared::{HttpApi, ThinkingTimer};
use cyrano_domain::entities::{BilledCall, LlmTurn};
use cyrano_domain::exceptions::ProviderResult;
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{LlmEvent, ProviderState, StopReason};
use cyrano_shared::json::Lenient;
use serde_json::Value;
use std::collections::BTreeMap;

/// A Responses API reply while it streams in.
pub(super) struct OpenAiResponsesReply<'a> {
    api: &'a HttpApi,
    on_event: LlmEventFn<'a>,
    timer: ThinkingTimer,
    /// The item and summary part the last piece of reasoning belonged to.
    last_summary: Option<(String, u64)>,
    /// Finished output items, by their place in the output.
    items: BTreeMap<u64, Value>,
    /// The response object of the closing event.
    finished: Option<ResponseObject>,
}

impl<'a> OpenAiResponsesReply<'a> {
    pub(super) fn new(api: &'a HttpApi, on_event: LlmEventFn<'a>) -> Self {
        Self {
            api,
            on_event,
            timer: ThinkingTimer::start(),
            last_summary: None,
            items: BTreeMap::new(),
            finished: None,
        }
    }

    pub(super) fn read(&mut self, event: ResponsesEvent) -> ProviderResult<()> {
        match event.kind.as_str() {
            "response.output_text.delta" => self.read_text(&event.delta),
            "response.reasoning_summary_text.delta" | "response.reasoning_text.delta" => {
                self.read_reasoning(event);
            }
            "response.output_item.added" => self.read_started_item(&Lenient::read(&event.item)),
            // The finished item is complete, `encrypted_content` included.
            "response.output_item.done" => {
                let index = event.output_index.unwrap_or(self.items.len() as u64);
                self.items.insert(index, event.item);
            }
            "response.completed" | "response.incomplete" => self.finished = Some(event.response.0),
            "response.failed" => {
                let message = event.response.error.message.as_deref();
                return Err(self.api.broken_reply(message.unwrap_or("the response failed")));
            }
            "error" => {
                let message = event.message.as_deref();
                return Err(self.api.broken_reply(message.unwrap_or("stream error")));
            }
            _ => {}
        }
        Ok(())
    }

    fn read_text(&mut self, delta: &str) {
        self.timer.end();
        if !delta.is_empty() {
            (self.on_event)(LlmEvent::TextDelta(delta.to_string()));
        }
    }

    fn read_reasoning(&mut self, event: ResponsesEvent) {
        if event.delta.is_empty() {
            return;
        }
        // A new summary part starts a new paragraph.
        let part = (event.item_id.0, *event.summary_index);
        if self.timer.has_thought() && self.last_summary.as_ref() != Some(&part) {
            (self.on_event)(LlmEvent::ThinkingDelta("\n\n".into()));
        }
        self.last_summary = Some(part);
        self.timer.think();
        (self.on_event)(LlmEvent::ThinkingDelta(event.delta.0));
    }

    fn read_started_item(&mut self, item: &OutputItem) {
        if *item.kind != "function_call" {
            return;
        }
        self.timer.end();
        (self.on_event)(LlmEvent::ToolUseStarted {
            id: item.call_id.to_string(),
            name: item.name.to_string(),
        });
    }

    /// The turn, from the response's own output or, when it lists none, the items streamed.
    pub(super) fn finish(self, provider: &str) -> ProviderResult<LlmTurn> {
        let response = self.finished.ok_or_else(|| {
            self.api
                .broken_reply("the stream ended before the response finished")
        })?;
        let output = match response.output.as_array() {
            Some(items) if !items.is_empty() => items.clone(),
            _ => self.items.into_values().collect(),
        };
        let thinking_ms = self.timer.duration_ms();
        Ok(Self::to_turn(provider, output, response, thinking_ms))
    }

    /// Turns the finished output items into a turn.
    fn to_turn(
        provider: &str,
        output: Vec<Value>,
        response: ResponseObject,
        thinking_ms: Option<u64>,
    ) -> LlmTurn {
        let items: Vec<OutputItem> = output.iter().map(Lenient::read).collect();
        let call = BilledCall {
            served_by: response.model.0.clone(),
            usage: (&*response.usage).into(),
            fast: *response.service_tier == "priority",
            reported_cost: response.usage.reported_cost(),
        };
        LlmTurn {
            blocks: items.iter().filter_map(|item| item.block(thinking_ms)).collect(),
            stop: Self::stop_reason(&items, response.incomplete_details.reason.as_deref()),
            usage: call.usage,
            served_by: response.model.0,
            calls: vec![call],
            provider_state: (!output.is_empty()).then(|| ProviderState {
                provider: provider.into(),
                data: Value::Array(output).to_string(),
            }),
        }
    }

    /// The text of the last refusal, empty when the model gave none.
    fn refusal(items: &[OutputItem]) -> Option<&str> {
        items
            .iter()
            .filter(|item| *item.kind == "message")
            .flat_map(|item| item.contents("refusal"))
            .last()
            .map(|content| content.refusal.as_str())
    }

    fn stop_reason(items: &[OutputItem], incomplete_reason: Option<&str>) -> StopReason {
        if let Some(text) = Self::refusal(items) {
            return StopReason::Refusal((!text.is_empty()).then(|| text.to_string()));
        }
        let has_calls = items.iter().any(|item| *item.kind == "function_call");
        match incomplete_reason {
            _ if has_calls => StopReason::ToolUse,
            Some("max_output_tokens") => StopReason::MaxTokens,
            Some("content_filter") => StopReason::Refusal(None),
            Some(other) => StopReason::Other(other.into()),
            None => StopReason::EndTurn,
        }
    }
}

#[cfg(test)]
#[path = "openai_responses_reply_tests.rs"]
mod tests;
