use super::gemini_client::GeminiClient;
use super::gemini_wire::{FunctionCall, GeminiEvent, Part};
use crate::clients::llm::shared::TurnAccumulator;
use cyrano_domain::entities::LlmTurn;
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{ProviderState, StopReason};
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};

/// A Gemini reply while it streams in.
pub(super) struct GeminiReply<'a> {
    turn: TurnAccumulator<'a>,
    /// The parts as they came, to replay on the next request.
    raw_parts: Vec<Value>,
    /// Why Gemini refused the prompt.
    blocked: Option<String>,
}

impl<'a> GeminiReply<'a> {
    pub(super) fn new(on_event: LlmEventFn<'a>) -> Self {
        Self {
            turn: TurnAccumulator::new(on_event),
            raw_parts: Vec::new(),
            blocked: None,
        }
    }

    pub(super) fn read(&mut self, event: GeminiEvent) {
        if let Some(reason) = event.prompt_feedback.0.block_reason.0 {
            self.blocked = Some(reason);
        }
        if let Some(model) = event.model_version.0 {
            self.turn.served_by = Some(model);
        }
        if let Some(usage) = &event.usage_metadata {
            self.turn.usage = usage.into();
        }
        let Some(candidate) = event.candidates.first() else {
            return;
        };
        for part in candidate.content.parts.as_array().into_iter().flatten() {
            self.read_part(part);
        }
        if let Some(reason) = &*candidate.finish_reason {
            self.turn.finish_reason = Some(reason.clone());
        }
    }

    fn read_part(&mut self, raw: &Value) {
        Self::push_part(&mut self.raw_parts, raw);
        let part: Part = Lenient::read(raw);
        if *part.thought {
            self.turn.add_thinking(&part.text);
        } else {
            self.turn.add_text(&part.text);
        }
        if let Some(call) = part.function_call {
            self.read_call(call);
        }
    }

    /// Gemini sends each call whole.
    fn read_call(&mut self, call: FunctionCall) {
        // Gemini 3 ids every call; older models leave it to us.
        let id = call.id.0.filter(|id| !id.is_empty()).unwrap_or_else(|| {
            format!(
                "gemini_{}_{}",
                self.turn.call_count(),
                uuid::Uuid::now_v7().simple()
            )
        });
        let input = match call.args {
            Value::Null => json!({}),
            args => args,
        };
        self.turn.announce_call(&id, &call.name);
        self.turn.add_call(id, call.name.0, input);
    }

    pub(super) fn finish(self) -> LlmTurn {
        if let Some(reason) = self.blocked {
            let stop = StopReason::Refusal(Some(format!("Gemini blocked the prompt ({reason})")));
            return LlmTurn {
                blocks: vec![],
                ..self.turn.finish(stop)
            };
        }
        let provider_state = (!self.raw_parts.is_empty()).then(|| ProviderState {
            provider: GeminiClient::PROVIDER_ID.into(),
            data: Value::Array(self.raw_parts).to_string(),
        });
        let stop = Self::stop_reason(self.turn.finish_reason.as_deref(), self.turn.has_calls());
        LlmTurn {
            provider_state,
            ..self.turn.finish(stop)
        }
    }

    fn stop_reason(finish_reason: Option<&str>, has_calls: bool) -> StopReason {
        match finish_reason {
            _ if has_calls => StopReason::ToolUse,
            Some("MAX_TOKENS") => StopReason::MaxTokens,
            Some(
                reason @ ("SAFETY"
                | "RECITATION"
                | "PROHIBITED_CONTENT"
                | "BLOCKLIST"
                | "SPII"
                | "IMAGE_SAFETY"
                | "IMAGE_PROHIBITED_CONTENT"),
            ) => StopReason::Refusal(Some(format!("Gemini stopped the reply ({reason})"))),
            Some("STOP") | Some("FINISH_REASON_UNSPECIFIED") | None => StopReason::EndTurn,
            Some("MALFORMED_FUNCTION_CALL") => {
                StopReason::Other("Gemini produced a malformed tool call".into())
            }
            Some("MISSING_THOUGHT_SIGNATURE") => {
                StopReason::Other("Gemini rejected the history: a thought signature is missing".into())
            }
            Some(other) => StopReason::Other(other.into()),
        }
    }

    /// Appends a streamed part, joining it to the previous one only when both are plain,
    /// unsigned text of the same kind.
    fn push_part(parts: &mut Vec<Value>, part: &Value) {
        let plain = |part: &Value| {
            part.as_object().is_some_and(|fields| {
                fields.contains_key("text") && fields.keys().all(|key| key == "text" || key == "thought")
            })
        };
        if plain(part) {
            if let Some(last) = parts
                .last_mut()
                .filter(|last| plain(last) && last["thought"] == part["thought"])
            {
                let joined = format!(
                    "{}{}",
                    last["text"].as_str().unwrap_or_default(),
                    part["text"].as_str().unwrap_or_default()
                );
                last["text"] = Value::String(joined);
                return;
            }
            if part["text"].as_str().is_some_and(str::is_empty) {
                return;
            }
        }
        parts.push(part.clone());
    }
}

#[cfg(test)]
#[path = "gemini_reply_tests.rs"]
mod tests;
