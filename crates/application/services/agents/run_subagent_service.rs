use crate::request::{EndAgentRunServiceRequest, RunAgentServiceRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{EndAgentRunService, RunAgentService};
use async_trait::async_trait;
use cyrano_domain::entities::{AgentRun, AgentRunId, Message, MessageId, Session, SessionId, ToolCall};
use cyrano_domain::exceptions::AgentError;
use cyrano_domain::ports::{
    CurrentTime, EmitEvent, GenerateId, RegisterSubagentRun, RegisterSubagentRunInput, ReleaseAgentSlot,
    RunSubagent, RunSubagentInput,
};
use cyrano_domain::repositories::{
    AgentRunRepository, MessageRepository, SessionRepository, ToolCallRepository,
};
use cyrano_domain::value_objects::{AgentRunEnd, Block, DomainEvent, Role, SubagentReport, Usage};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`RunSubagentService`] needs.
pub struct RunSubagentServiceDeps {
    pub runner: Arc<RunAgentService>,
    pub end_run: Arc<EndAgentRunService>,
    pub sessions: Arc<dyn SessionRepository>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub messages: Arc<dyn MessageRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub register: Arc<dyn RegisterSubagentRun>,
    pub release_slot: Arc<dyn ReleaseAgentSlot>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Runs a subagent as the agent of a session of its own, which works in its parent's files with
/// its parent's model, and waits for it.
pub struct RunSubagentService {
    deps: RunSubagentServiceDeps,
}

impl RunSubagentService {
    pub fn new(deps: RunSubagentServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl RunSubagent for RunSubagentService {
    async fn execute<'a>(&self, input: RunSubagentInput<'a>) -> Result<SubagentReport, DomainError> {
        let parent_run = self.parent_run(input.parent.id).await?;
        let session = self.session(&input);
        let prompt = self.prompt(session.id, input.task.prompt);
        let mut run = AgentRun::new(
            AgentRunId(self.deps.ids.execute()),
            session.id,
            prompt.id,
            self.deps.clock.execute(),
        );
        run.start(self.deps.clock.execute())?;
        let run_id = run.id;
        self.deps.register.execute(RegisterSubagentRunInput {
            run_id,
            parent_run_id: parent_run.id,
        });
        if let Err(error) = self.create(&session, &run, &prompt).await {
            self.deps.release_slot.execute(run_id);
            return Err(error);
        }
        self.deps.events.execute(DomainEvent::MessageAdded(prompt));
        self.deps
            .events
            .execute(DomainEvent::AgentRunUpdated(run.clone()));
        let end = self.run_to_the_end(run).await;
        self.report(session.id, run_id, end).await
    }
}

impl RunSubagentService {
    /// The run that started it: the last of its session, which has not ended.
    async fn parent_run(&self, parent: SessionId) -> Result<AgentRun, DomainError> {
        self.deps
            .runs
            .get_last(parent)
            .await?
            .ok_or_else(|| AgentError::RunNotFound(format!("of session {parent}")).into())
    }

    fn session(&self, input: &RunSubagentInput<'_>) -> Session {
        let parent = input.parent;
        Session {
            parent_id: Some(parent.id),
            title: input.task.title.clone(),
            branch: parent.branch.clone(),
            base_branch: parent.base_branch.clone(),
            worktree_path: parent.worktree_path.clone(),
            agent_mode: input.task.access.agent_mode(),
            model: parent.model.clone(),
            effort: parent.effort,
            fast: parent.fast,
            compact_at: parent.compact_at,
            ..Session::new(
                SessionId(input.call_id.0),
                parent.project_id,
                self.deps.clock.execute(),
            )
        }
    }

    fn prompt(&self, session_id: SessionId, text: String) -> Message {
        Message {
            id: MessageId(self.deps.ids.execute()),
            session_id,
            role: Role::User,
            blocks: vec![Block::Text { text }],
            model: None,
            usage: None,
            provider_state: None,
            created_at: self.deps.clock.execute(),
        }
    }

    /// Stores the session with its prompt and its run, or nothing.
    async fn create(&self, session: &Session, run: &AgentRun, prompt: &Message) -> Result<(), DomainError> {
        self.deps.sessions.create(session).await?;
        if let Err(error) = self.deps.runs.create(run, prompt).await {
            self.deps
                .sessions
                .delete(session.id)
                .await
                .or_log("delete the session of a subagent that did not start");
            return Err(error.into());
        }
        Ok(())
    }

    /// In a task of its own, so a panic ends this run and not its parent's.
    async fn run_to_the_end(&self, run: AgentRun) -> AgentRunEnd {
        let run_id = run.id;
        let runner = self.deps.runner.clone();
        let task = tokio::spawn(async move { runner.execute(RunAgentServiceRequest { run }).await });
        let end = task.await.map_or_else(
            |error| AgentRunEnd::Failed {
                message: error.to_string(),
            },
            |response| response.end,
        );
        // One whose end can't be saved is found and ended when the app opens again.
        self.deps
            .end_run
            .execute(EndAgentRunServiceRequest {
                run_id,
                end: end.clone(),
            })
            .await
            .or_log("save the end of a subagent's run");
        end
    }

    async fn report(
        &self,
        session_id: SessionId,
        run_id: AgentRunId,
        end: AgentRunEnd,
    ) -> Result<SubagentReport, DomainError> {
        let messages = self.deps.messages.list_by_session(session_id).await?;
        let calls = self.deps.tool_calls.list_by_run(run_id).await?;
        let last_reply = messages
            .iter()
            .rfind(|message| message.role == Role::Assistant)
            .map(Message::text)
            .filter(|text| !text.trim().is_empty());
        Ok(SubagentReport {
            end,
            text: last_reply,
            edited: calls.iter().any(ToolCall::edited_files),
            tokens: messages
                .iter()
                .filter_map(|message| message.usage.as_ref())
                .map(Usage::context_tokens)
                .sum(),
        })
    }
}

#[cfg(test)]
#[path = "run_subagent_service_tests.rs"]
mod tests;
