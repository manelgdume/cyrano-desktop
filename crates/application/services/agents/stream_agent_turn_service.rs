use crate::request::{
    RecordUsageServiceRequest, ResolveProviderConfigServiceRequest, StreamAgentTurnServiceRequest,
};
use crate::response::StreamAgentTurnServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{RecordUsageService, ResolveProviderConfigService};
use cyrano_domain::entities::{LlmTurn, ProviderConfig};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::{EmitEvent, StreamLlmTurn, StreamLlmTurnInput, WaitAgentStopped, WaitFor};
use cyrano_domain::value_objects::{
    AgentActivity, AgentTurn, Block, DeltaKind, DomainEvent, LlmEvent, ModelAnswer, ReplyUse, RequestUsage,
};
use cyrano_shared::errors::{DomainError, OrLog};
use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What [`StreamAgentTurnService`] needs.
pub struct StreamAgentTurnServiceDeps {
    pub provider_config: Arc<ResolveProviderConfigService>,
    pub stream: Arc<dyn StreamLlmTurn>,
    pub record_usage: Arc<RecordUsageService>,
    pub wait_stopped: Arc<dyn WaitAgentStopped>,
    pub wait_for: Arc<dyn WaitFor>,
    pub events: Arc<dyn EmitEvent>,
}

/// Streams one reply to the UI as it is written, and notes what it cost. "Stop" cuts it short,
/// and what was written is kept. A provider that is busy or drops the connection is asked again.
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
        let config = self
            .deps
            .provider_config
            .execute(ResolveProviderConfigServiceRequest {
                provider_id: &request.model.provider,
            })
            .await?
            .config;
        let mut waits = Self::WAITS.iter().zip(1..);
        loop {
            let (finished, written) = self.ask(&config, &request).await;
            let error = match finished {
                None => return Ok(Self::turn(AgentTurn::Stopped(written.into_blocks()))),
                Some(Ok(turn)) => return Ok(Self::turn(AgentTurn::Finished(turn))),
                Some(Err(ProviderError::ContextExceeded(reason))) => {
                    return Ok(StreamAgentTurnServiceResponse {
                        answer: ModelAnswer::ContextExceeded(reason),
                    })
                }
                Some(Err(error)) => error,
            };
            // A server of this computer that fails is not busy: it is not running, or broke.
            let next = waits.next().filter(|_| !config.local);
            let retry = next.and_then(|(seconds, number)| Self::retry(&error, *seconds, number));
            let Some(retry) = retry else {
                return Err(error.into());
            };
            if self.wait_for(&request, retry).await.is_break() {
                return Ok(Self::turn(AgentTurn::Stopped(Vec::new())));
            }
        }
    }
}

/// The next time to ask a provider that failed.
struct Retry {
    /// From 1.
    number: u32,
    wait: Duration,
    reason: String,
}

impl StreamAgentTurnService {
    /// Seconds before each new try.
    const WAITS: [u64; 5] = [2, 4, 8, 16, 30];
    /// Longer than this the user is better off knowing why it stopped.
    const MAX_WAIT: Duration = Duration::from_secs(60);

    fn turn(turn: AgentTurn) -> StreamAgentTurnServiceResponse {
        StreamAgentTurnServiceResponse {
            answer: ModelAnswer::Turn(turn),
        }
    }

    /// Asks the model once, and notes what it used. `None` when the user stopped it.
    async fn ask(
        &self,
        config: &ProviderConfig,
        request: &StreamAgentTurnServiceRequest<'_>,
    ) -> (Option<ProviderResult<LlmTurn>>, PartialReply) {
        let written = Mutex::new(PartialReply::default());
        let on_event = |event: LlmEvent| self.receive(request, event, &written);
        let ask = async {
            written.lock().unwrap().asked = true;
            let input = StreamLlmTurnInput {
                config,
                request: request.request.clone(),
                on_event: &on_event,
            };
            self.deps.stream.execute(input).await
        };
        let finished = tokio::select! {
            // First: a run that was already stopped asks the model for nothing.
            biased;
            () = self.deps.wait_stopped.execute(request.run_id) => None,
            turn = ask => Some(turn),
        };
        let written = written.into_inner().unwrap_or_default();
        if let Some(usage) = written.usage(finished.as_ref()) {
            self.record(RecordUsageServiceRequest {
                session_id: request.billed_session_id,
                config,
                model: request.model,
                usage,
            })
            .await;
        }
        (finished, written)
    }

    /// `None` when asking again would not help, or would take too long.
    fn retry(error: &ProviderError, seconds: u64, number: u32) -> Option<Retry> {
        let ProviderError::Temporary { reason, retry_after } = error else {
            return None;
        };
        let wait = Duration::from_secs(seconds).max(retry_after.unwrap_or_default());
        (wait <= Self::MAX_WAIT).then(|| Retry {
            number,
            wait,
            reason: reason.clone(),
        })
    }

    /// `Break` when the user stopped the agent meanwhile.
    async fn wait_for(&self, request: &StreamAgentTurnServiceRequest<'_>, retry: Retry) -> ControlFlow<()> {
        self.deps.events.execute(DomainEvent::AgentActivityChanged {
            session_id: request.session_id,
            activity: AgentActivity::Retrying {
                retry: retry.number,
                retries: Self::WAITS.len() as u32,
                wait_ms: retry.wait.as_millis() as u64,
                reason: retry.reason,
            },
        });
        tokio::select! {
            biased;
            () = self.deps.wait_stopped.execute(request.run_id) => ControlFlow::Break(()),
            () = self.deps.wait_for.execute(retry.wait) => ControlFlow::Continue(()),
        }
    }

    /// A reply is not lost because its cost cannot be written down.
    async fn record(&self, request: RecordUsageServiceRequest<'_>) {
        self.deps
            .record_usage
            .execute(request)
            .await
            .or_log("record what the model used");
    }

    /// Keeps a piece of the reply, and sends it to the UI if it is for the user.
    fn receive(
        &self,
        request: &StreamAgentTurnServiceRequest<'_>,
        event: LlmEvent,
        written: &Mutex<PartialReply>,
    ) {
        written.lock().unwrap().began = true;
        let (kind, text) = match event {
            LlmEvent::TextDelta(text) => (DeltaKind::Text, text),
            LlmEvent::ThinkingDelta(text) => (DeltaKind::Thinking, text),
            LlmEvent::ToolUseStarted { .. } => return,
        };
        written.lock().unwrap().add(kind, &text);
        if request.reply_use == ReplyUse::Summary {
            return;
        }
        self.deps.events.execute(DomainEvent::AssistantDelta {
            session_id: request.session_id,
            kind,
            text,
        });
    }
}

#[cfg(test)]
#[path = "stream_agent_turn_service_tests.rs"]
mod tests;
