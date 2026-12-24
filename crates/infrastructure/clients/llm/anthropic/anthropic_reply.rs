use super::anthropic_billing::AnthropicBilling;
use super::anthropic_client::AnthropicClient;
use anthropic::types::beta::messages::{
    BetaContentBlock, BetaContentBlockDelta, BetaContentBlockStartEventContentBlock, BetaMessage,
    BetaMessageStreamEvent, BetaStopDetails, BetaStopReason,
};
use cyrano_domain::entities::LlmTurn;
use cyrano_domain::exceptions::ProviderResult;
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{Block, LlmEvent, ProviderState, StopReason};
use std::collections::HashMap;
use std::time::Instant;

/// Reports a reply's events and times its thinking blocks, by their index. The SDK itself
/// joins the pieces into the finished message.
pub(super) struct AnthropicReply<'a> {
    on_event: LlmEventFn<'a>,
    thinking_started: HashMap<usize, Instant>,
    thinking_ms: HashMap<usize, u64>,
}

impl<'a> AnthropicReply<'a> {
    pub(super) fn new(on_event: LlmEventFn<'a>) -> Self {
        Self {
            on_event,
            thinking_started: HashMap::new(),
            thinking_ms: HashMap::new(),
        }
    }

    pub(super) fn read(&mut self, event: &BetaMessageStreamEvent) {
        if let Some(text) = event.text_delta() {
            (self.on_event)(LlmEvent::TextDelta(text.to_string()));
            return;
        }
        match event {
            BetaMessageStreamEvent::ContentBlockStart(start) => {
                self.start_block(start.index as usize, &start.content_block)
            }
            BetaMessageStreamEvent::ContentBlockDelta(delta) => {
                if let BetaContentBlockDelta::Thinking(thinking) = &delta.delta {
                    (self.on_event)(LlmEvent::ThinkingDelta(thinking.thinking.clone()));
                }
            }
            BetaMessageStreamEvent::ContentBlockStop(stop) => self.stop_block(stop.index as usize),
            _ => {}
        }
    }

    fn start_block(&mut self, index: usize, block: &BetaContentBlockStartEventContentBlock) {
        match block {
            BetaContentBlockStartEventContentBlock::Thinking(_) => {
                self.thinking_started.insert(index, Instant::now());
            }
            BetaContentBlockStartEventContentBlock::ToolUse(call) => {
                (self.on_event)(LlmEvent::ToolUseStarted {
                    id: call.id.clone(),
                    name: call.name.clone(),
                })
            }
            _ => {}
        }
    }

    fn stop_block(&mut self, index: usize) {
        if let Some(started) = self.thinking_started.remove(&index) {
            self.thinking_ms
                .insert(index, started.elapsed().as_millis() as u64);
        }
    }

    /// The turn, once the SDK has joined the pieces into `message`.
    pub(super) fn finish(self, message: BetaMessage) -> ProviderResult<LlmTurn> {
        let (message, thinking_ms) = Self::clean(message, self.thinking_ms);
        Self::to_turn(message, &thinking_ms)
    }

    /// Readies a finished message for display and replay, as the fallback docs ask:
    /// before the last `fallback` block, the declining model's thinking and client tool
    /// calls go (its text and the `fallback` block itself stay in place); empty text
    /// blocks go everywhere, since requests reject them. Returns the thinking durations
    /// re-keyed to the kept blocks.
    fn clean(
        mut message: BetaMessage,
        thinking_ms: HashMap<usize, u64>,
    ) -> (BetaMessage, HashMap<usize, u64>) {
        let last_fallback = message
            .content
            .iter()
            .rposition(|block| matches!(block, BetaContentBlock::Fallback(_)));
        let keep: Vec<bool> = message
            .content
            .iter()
            .enumerate()
            .map(|(index, block)| match block {
                BetaContentBlock::Text(text) => !text.text.is_empty(),
                BetaContentBlock::Thinking(_)
                | BetaContentBlock::RedactedThinking(_)
                | BetaContentBlock::ToolUse(_) => last_fallback.is_none_or(|fallback| index > fallback),
                _ => true,
            })
            .collect();
        let mut durations = HashMap::new();
        let mut kept = 0;
        for (index, is_kept) in keep.iter().enumerate() {
            if *is_kept {
                if let Some(duration) = thinking_ms.get(&index) {
                    durations.insert(kept, *duration);
                }
                kept += 1;
            }
        }
        let mut flags = keep.into_iter();
        message.content.retain(|_| flags.next().unwrap_or(true));
        (message, durations)
    }

    fn to_turn(message: BetaMessage, thinking_ms: &HashMap<usize, u64>) -> ProviderResult<LlmTurn> {
        let data = serde_json::to_string(&message).map_err(AnthropicClient::failure)?;
        Ok(LlmTurn {
            blocks: Self::blocks(&message, thinking_ms)?,
            stop: Self::stop_reason(&message),
            usage: AnthropicBilling::usage(&message.usage),
            calls: AnthropicBilling::calls(&message),
            served_by: Some(message.model.to_string()),
            provider_state: Some(ProviderState {
                provider: AnthropicClient::PROVIDER_ID.into(),
                data,
            }),
        })
    }

    /// The blocks the user sees. `thinking_ms` holds each thinking block's duration by index.
    fn blocks(message: &BetaMessage, thinking_ms: &HashMap<usize, u64>) -> ProviderResult<Vec<Block>> {
        let mut blocks = Vec::new();
        for (index, block) in message.content.iter().enumerate() {
            match block {
                BetaContentBlock::Text(text) if !text.text.is_empty() => blocks.push(Block::Text {
                    text: text.text.clone(),
                }),
                BetaContentBlock::Thinking(thinking) => blocks.push(Block::Thinking {
                    text: thinking.thinking.clone(),
                    duration_ms: thinking_ms.get(&index).copied(),
                }),
                BetaContentBlock::ToolUse(call) => blocks.push(Block::ToolUse {
                    id: call.id.clone(),
                    name: call.name.clone(),
                    input: serde_json::to_value(&call.input).map_err(AnthropicClient::failure)?,
                }),
                _ => {}
            }
        }
        Ok(blocks)
    }

    fn stop_reason(message: &BetaMessage) -> StopReason {
        match &message.stop_reason {
            Some(BetaStopReason::EndTurn) | None => StopReason::EndTurn,
            Some(BetaStopReason::ToolUse) => StopReason::ToolUse,
            Some(BetaStopReason::MaxTokens) => StopReason::MaxTokens,
            Some(BetaStopReason::Refusal) => StopReason::Refusal(match &message.stop_details {
                Some(BetaStopDetails::Refusal(details)) => details.explanation.clone(),
                _ => None,
            }),
            Some(other) => StopReason::Other(format!("{other:?}")),
        }
    }
}

#[cfg(test)]
#[path = "anthropic_reply_tests.rs"]
mod tests;
