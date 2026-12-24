use crate::request::{
    RecordUsageServiceRequest, ResolveProviderConfigServiceRequest, StreamAgentTurnServiceRequest,
};
use crate::response::StreamAgentTurnServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{RecordUsageService, ResolveProviderConfigService};
use cyrano_domain::entities::{LlmTurn, SessionId};
use cyrano_domain::exceptions::ProviderResult;
use cyrano_domain::ports::{EmitEvent, StreamLlmTurn, StreamLlmTurnInput, WaitAgentStopped};
use cyrano_domain::value_objects::{AgentTurn, Block, DeltaKind, DomainEvent, LlmEvent, RequestUsage};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::{Arc, Mutex};

/// What [`StreamAgentTurnService`] needs.
pub struct StreamAgentTurnServiceDeps {
    pub provider_config: Arc<ResolveProviderConfigService>,
    pub stream: Arc<dyn StreamLlmTurn>,
    pub record_usage: Arc<RecordUsageService>,
    pub wait_stopped: Arc<dyn WaitAgentStopped>,
    pub events: Arc<dyn EmitEvent>,
}

/// Streams one reply to the UI as it is written, and notes what it cost. "Stop" cuts it short,
/// and what was written is kept.
pub struct StreamAgentTurnService {
    deps: StreamAgentTurnServiceDeps,
}

/// What of a reply has arrived.
#[derive(Default)]
struct PartialReply {
    /// The model was asked for it.
    asked: bool,
    /// The model answered something, which is billed even if the rest never comes.
    began: bool,
    thinking: String,
    text: String,
}

impl PartialReply {
    /// What a reply that ended like this used; `None` when there is nothing to pay.
    fn usage(&self, finished: Option<&ProviderResult<LlmTurn>>) -> Option<RequestUsage> {
        match finished {
            Some(Ok(turn)) => Some(RequestUsage::Measured(turn.calls.clone())),
            Some(Err(_)) => self.began.then_some(RequestUsage::Unmeasured),
            None => self.asked.then_some(RequestUsage::Unmeasured),
        }
    }

    fn add(&mut self, kind: DeltaKind, text: &str) {
        match kind {
            DeltaKind::Text => self.text.push_str(text),
            DeltaKind::Thinking => self.thinking.push_str(text),
        }
    }

    /// Nothing without text: a reply that is only thinking tells the model nothing later.
    fn into_blocks(self) -> Vec<Block> {
        if self.text.trim().is_empty() {
            return Vec::new();
        }
        let thinking = (!self.thinking.is_empty()).then_some(Block::Thinking {
            text: self.thinking,
            duration_ms: None,
        });
        let text = Block::Text { text: self.text };
        thinking.into_iter().chain([text]).collect()
    }
}

#[cfg_attr(test, mockall::automock)]
impl StreamAgentTurnService {
    pub fn new(deps: StreamAgentTurnServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: StreamAgentTurnServiceRequest<'a>,
    ) -> Result<StreamAgentTurnServiceResponse, DomainError> {
        let StreamAgentTurnServiceRequest {
            session_id,
            billed_session_id,
            run_id,
            model,
            request,
        } = request;
        let config = self
            .deps
            .provider_config
            .execute(ResolveProviderConfigServiceRequest {
                provider_id: &model.provider,
            })
            .await?
            .config;
        let written = Mutex::new(PartialReply::default());
        let on_event = |event: LlmEvent| self.show(session_id, event, &written);
        let ask = async {
            written.lock().unwrap().asked = true;
            let input = StreamLlmTurnInput {
                config: &config,
                request,
                on_event: &on_event,
            };
            self.deps.stream.execute(input).await
        };
        let finished = tokio::select! {
            // First: a run that was already stopped asks the model for nothing.
            biased;
            () = self.deps.wait_stopped.execute(run_id) => None,
            turn = ask => Some(turn),
        };
        let written = written.into_inner().unwrap_or_default();
        if let Some(usage) = written.usage(finished.as_ref()) {
            self.record(RecordUsageServiceRequest {
                session_id: billed_session_id,
                config: &config,
                model,
                usage,
            })
            .await;
        }
        let turn = match finished.transpose()? {
            Some(turn) => AgentTurn::Finished(turn),
            None => AgentTurn::Stopped(written.into_blocks()),
        };
        Ok(StreamAgentTurnServiceResponse { turn })
    }
}

impl StreamAgentTurnService {
    /// A reply is not lost because its cost cannot be written down.
    async fn record(&self, request: RecordUsageServiceRequest<'_>) {
        self.deps
            .record_usage
            .execute(request)
            .await
            .or_log("record what the model used");
    }

    /// Keeps a piece of the reply and sends it to the UI.
    fn show(&self, session_id: SessionId, event: LlmEvent, written: &Mutex<PartialReply>) {
        written.lock().unwrap().began = true;
        let (kind, text) = match event {
            LlmEvent::TextDelta(text) => (DeltaKind::Text, text),
            LlmEvent::ThinkingDelta(text) => (DeltaKind::Thinking, text),
            LlmEvent::ToolUseStarted { .. } => return,
        };
        written.lock().unwrap().add(kind, &text);
        self.deps.events.execute(DomainEvent::AssistantDelta {
            session_id,
            kind,
            text,
        });
    }
}

#[cfg(test)]
#[path = "stream_agent_turn_service_tests.rs"]
mod tests;
