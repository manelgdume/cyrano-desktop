use crate::request::{
    EndAgentRunServiceRequest, RunAgentServiceRequest, RunMoment, RunMomentHooksServiceRequest,
    SaveAgentRunServiceRequest, StartAgentServiceRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{EndAgentRunService, RunAgentService, RunMomentHooksService, SaveAgentRunService};
use cyrano_domain::entities::{AgentRun, AgentRunId, Message};
use cyrano_domain::ports::{
    ClaimAgentSlot, ClaimAgentSlotInput, CurrentTime, EmitEvent, GenerateId, ReleaseAgentSlot, WaitAgentSlot,
    WaitAgentSlotInput,
};
use cyrano_domain::repositories::{AgentRunRepository, SettingsRepository};
use cyrano_domain::value_objects::{AgentRunEnd, AgentRunState, AgentSlotClaim, DomainEvent};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`StartAgentService`] needs.
#[derive(Clone)]
pub struct StartAgentServiceDeps {
    pub runner: Arc<RunAgentService>,
    pub save_run: Arc<SaveAgentRunService>,
    pub end_run: Arc<EndAgentRunService>,
    pub run_hooks: Arc<RunMomentHooksService>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub settings: Arc<dyn SettingsRepository>,
    pub claim_slot: Arc<dyn ClaimAgentSlot>,
    pub wait_slot: Arc<dyn WaitAgentSlot>,
    pub release_slot: Arc<dyn ReleaseAgentSlot>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Stores a prompt and starts the run that answers it in the background, or queues it when
/// `max_parallel_agents` runs are already going.
#[derive(Clone)]
pub struct StartAgentService {
    deps: StartAgentServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl StartAgentService {
    pub fn new(deps: StartAgentServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: StartAgentServiceRequest) -> Result<(), DomainError> {
        let StartAgentServiceRequest {
            prompt,
            context_tokens,
        } = request;
        let max_parallel = usize::from(self.deps.settings.get().await?.max_parallel_agents);
        let run = self.create_run(&prompt, context_tokens, max_parallel).await?;
        self.deps.events.execute(DomainEvent::MessageAdded(prompt));
        self.deps
            .events
            .execute(DomainEvent::AgentRunUpdated(run.clone()));
        let service = self.clone();
        tokio::spawn(async move { service.run_in_background(run, max_parallel).await });
        Ok(())
    }
}

impl StartAgentService {
    /// Takes a slot, or a place in the queue when every slot is busy, and stores the run with its
    /// prompt. It gives the slot back if it can't.
    async fn create_run(
        &self,
        prompt: &Message,
        context_tokens: u64,
        max_parallel: usize,
    ) -> Result<AgentRun, DomainError> {
        let now = self.deps.clock.execute();
        let id = AgentRunId(self.deps.ids.execute());
        let mut run = AgentRun {
            context_tokens,
            ..AgentRun::new(id, prompt.session_id, prompt.id, now)
        };
        let claim = self.deps.claim_slot.execute(ClaimAgentSlotInput {
            run_id: id,
            max_parallel,
        });
        if claim == AgentSlotClaim::Running {
            run.start(now)?;
        }
        if let Err(error) = self.deps.runs.create(&run, prompt).await {
            self.deps.release_slot.execute(id);
            return Err(error.into());
        }
        Ok(run)
    }

    async fn run_in_background(&self, run: AgentRun, max_parallel: usize) {
        let (run_id, session_id) = (run.id, run.session_id);
        let end = self.run_to_the_end(run, max_parallel).await;
        if end != AgentRunEnd::Stopped {
            // Before the end is saved, so what they change in the files belongs to this run.
            self.deps
                .run_hooks
                .execute(RunMomentHooksServiceRequest {
                    run_id,
                    session_id,
                    moment: RunMoment::Ended(end.clone()),
                })
                .await;
        }
        // One whose end can't be saved is found and ended when the app opens again.
        self.deps
            .end_run
            .execute(EndAgentRunServiceRequest { run_id, end })
            .await
            .or_log("save the end of a run");
    }

    async fn run_to_the_end(&self, mut run: AgentRun, max_parallel: usize) -> AgentRunEnd {
        if run.state == AgentRunState::Queued {
            match self.wait_in_queue(&mut run, max_parallel).await {
                Ok(true) => {}
                Ok(false) => return AgentRunEnd::Stopped,
                Err(error) => return Self::failed(error),
            }
        }
        // Its own task, so a panic inside the run ends it like any other failure instead of
        // leaving it going until the app restarts.
        let runner = self.deps.runner.clone();
        let task = tokio::spawn(async move { runner.execute(RunAgentServiceRequest { run }).await });
        task.await.map_or_else(Self::failed, |response| response.end)
    }

    /// Waits for a slot and starts the run. `false` when it was stopped while it waited.
    async fn wait_in_queue(&self, run: &mut AgentRun, max_parallel: usize) -> Result<bool, DomainError> {
        let acquired = self
            .deps
            .wait_slot
            .execute(WaitAgentSlotInput {
                run_id: run.id,
                max_parallel,
            })
            .await;
        if acquired {
            run.start(self.deps.clock.execute())?;
            self.deps
                .save_run
                .execute(SaveAgentRunServiceRequest { run })
                .await?;
        }
        Ok(acquired)
    }

    fn failed(error: impl std::fmt::Display) -> AgentRunEnd {
        AgentRunEnd::Failed {
            message: error.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "start_agent_service_tests.rs"]
mod tests;
