use crate::request::{
    EndAgentRunServiceRequest, GetProjectServiceRequest, GetSessionServiceRequest, SaveAgentRunServiceRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, GetSessionService, SaveAgentRunService};
use cyrano_domain::entities::{AgentRun, AgentRunId};
use cyrano_domain::exceptions::AgentError;
use cyrano_domain::ports::{
    CurrentTime, DropSessionPermissions, EmitEvent, ReleaseAgentSlot, SaveCheckpoint, SaveCheckpointInput,
    StopSessionCommands,
};
use cyrano_domain::repositories::{AgentRunRepository, ToolCallRepository};
use cyrano_domain::value_objects::{AgentRole, AgentRunEnd, CheckpointName, DomainEvent};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`EndAgentRunService`] needs.
pub struct EndAgentRunServiceDeps {
    pub runs: Arc<dyn AgentRunRepository>,
    pub save_run: Arc<SaveAgentRunService>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub get_session: Arc<GetSessionService>,
    pub get_project: Arc<GetProjectService>,
    /// Saves the files when the agent is done, so a rewind can tell its changes from others.
    pub checkpoints: Arc<dyn SaveCheckpoint>,
    pub drop_permissions: Arc<dyn DropSessionPermissions>,
    /// Those that go on in the background.
    pub stop_commands: Arc<dyn StopSessionCommands>,
    pub release_slot: Arc<dyn ReleaseAgentSlot>,
    pub events: Arc<dyn EmitEvent>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Ends a run, however it went: the only way one ends. Nothing it started is left open, and its
/// slot is free for the next.
pub struct EndAgentRunService {
    deps: EndAgentRunServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl EndAgentRunService {
    pub fn new(deps: EndAgentRunServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: EndAgentRunServiceRequest) -> Result<(), DomainError> {
        let EndAgentRunServiceRequest { run_id, end } = request;
        let ended = self.end_run(run_id, end).await;
        // Even if it could not be saved: the run is over, and others wait for its slot.
        self.deps.release_slot.execute(run_id);
        ended
    }
}

impl EndAgentRunService {
    async fn end_run(&self, run_id: AgentRunId, end: AgentRunEnd) -> Result<(), DomainError> {
        let mut run = self
            .deps
            .runs
            .get(run_id)
            .await?
            .ok_or_else(|| AgentError::RunNotFound(run_id.to_string()))?;
        self.deps.drop_permissions.execute(run.session_id);
        self.deps.stop_commands.execute(run.session_id).await;
        // What changes from now on is not the agent's. Without a checkpoint (it is not a git
        // repository, or git failed) the run ends all the same.
        self.save_files(&run)
            .await
            .or_log("save the checkpoint of the end of a run");
        // The calls first: once the run has ended, nobody looks at them again.
        self.interrupt_open_calls(&run, &end).await?;
        run.end(end, self.deps.clock.execute())?;
        self.deps
            .save_run
            .execute(SaveAgentRunServiceRequest { run: &run })
            .await
    }

    /// What a subagent changed is in the checkpoint of its parent, which ends after it.
    async fn save_files(&self, run: &AgentRun) -> Result<(), DomainError> {
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id: run.session_id })
            .await?
            .session;
        if session.role() == AgentRole::Subagent {
            return Ok(());
        }
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: session.project_id,
            })
            .await?
            .project;
        let name = CheckpointName::after_message(session.id, run.prompt_id);
        let input = SaveCheckpointInput {
            dir: session.workdir(&project),
            name: name.as_str(),
        };
        Ok(self.deps.checkpoints.execute(input).await?)
    }

    /// Calls still pending, waiting for permission or running never finish.
    async fn interrupt_open_calls(&self, run: &AgentRun, end: &AgentRunEnd) -> Result<(), DomainError> {
        let reason = match end {
            AgentRunEnd::Interrupted => "Interrupted: the app closed before this call finished.",
            _ => "Interrupted: the agent ended before this call finished.",
        };
        for mut call in self.deps.tool_calls.list_by_run(run.id).await? {
            if !call.status.is_final() {
                call.interrupt(reason, self.deps.clock.execute());
                self.deps.tool_calls.save(&call).await?;
                self.deps.events.execute(DomainEvent::ToolCallUpdated(call));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "end_agent_run_service_tests.rs"]
mod tests;
