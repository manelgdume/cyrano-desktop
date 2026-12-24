use crate::request::{
    BuildAgentRequestServiceRequest, GetProjectServiceRequest, GetSessionServiceRequest,
    PrepareWorktreeServiceRequest, ResolveModelServiceRequest, RunAgentServiceRequest, RunMoment,
    RunMomentHooksServiceRequest, RunToolCallsServiceRequest, SaveAgentRunServiceRequest,
    StreamAgentTurnServiceRequest, UpdateSessionServiceRequest,
};
use crate::response::RunAgentServiceResponse;
use crate::services::ToolContext;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{
    BuildAgentRequestService, GetProjectService, GetSessionService, PrepareWorktreeService,
    ResolveModelService, RunMomentHooksService, RunToolCallsService, SaveAgentRunService,
    StreamAgentTurnService, UpdateSessionService,
};
use cyrano_domain::entities::{AgentRun, LlmTurn, Message, MessageId, Project, Session, SessionId, ToolCall};
use cyrano_domain::ports::{CurrentTime, EmitEvent, GenerateId, SaveCheckpoint, SaveCheckpointInput};
use cyrano_domain::repositories::{MessageRepository, ToolCallRepository};
use cyrano_domain::value_objects::{
    AgentRole, AgentRunEnd, AgentTurn, Block, Change, CheckpointName, DomainEvent, ModelRef, Role,
    SessionChanges, StopReason, TurnEnd,
};
use cyrano_shared::errors::{DomainError, OrLog};
use std::ops::ControlFlow;
use std::sync::Arc;

/// What the agent loop talks to.
pub struct RunAgentServiceDeps {
    pub get_session: Arc<GetSessionService>,
    pub update_session: Arc<UpdateSessionService>,
    pub get_project: Arc<GetProjectService>,
    pub messages: Arc<dyn MessageRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub resolve_model: Arc<ResolveModelService>,
    pub build_request: Arc<BuildAgentRequestService>,
    pub stream_turn: Arc<StreamAgentTurnService>,
    pub run_tools: Arc<RunToolCallsService>,
    pub save_run: Arc<SaveAgentRunService>,
    pub worktrees: Arc<PrepareWorktreeService>,
    /// Saves the files before each prompt runs, for rewind and fork.
    pub checkpoints: Arc<dyn SaveCheckpoint>,
    pub run_hooks: Arc<RunMomentHooksService>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// The agent loop: prompt → stream → tools (asking permission when needed) → repeat until
/// the model ends its turn. Each step is its own service; this one decides what comes next.
pub struct RunAgentService {
    deps: RunAgentServiceDeps,
}

/// Model calls per user prompt before the agent stops to check in.
const MAX_STEPS: usize = 200;

#[cfg_attr(test, mockall::automock)]
impl RunAgentService {
    pub fn new(deps: RunAgentServiceDeps) -> Self {
        Self { deps }
    }

    /// Runs until the turn is over, and says how it ended. A failure is one of the ways.
    pub async fn execute(&self, request: RunAgentServiceRequest) -> RunAgentServiceResponse {
        let RunAgentServiceRequest { mut run } = request;
        let end = self
            .run_steps(&mut run)
            .await
            .unwrap_or_else(|error| AgentRunEnd::Failed {
                message: error.to_string(),
            });
        RunAgentServiceResponse { end }
    }
}

impl RunAgentService {
    async fn run_steps(&self, run: &mut AgentRun) -> Result<AgentRunEnd, DomainError> {
        let project = self.prepare_files(run).await?;
        for _ in 0..MAX_STEPS {
            if let ControlFlow::Break(end) = self.run_step(run, &project).await? {
                return Ok(end);
            }
        }
        Ok(AgentRunEnd::StepLimit)
    }

    // ---- one step of the loop

    /// One model call and what it asks for. `Break` when the turn is over, with how it ended.
    async fn run_step(
        &self,
        run: &mut AgentRun,
        project: &Project,
    ) -> Result<ControlFlow<AgentRunEnd>, DomainError> {
        // Read again on each step: the user can change its mode or model while it works.
        let mut session = self.session(run.session_id).await?;
        let model = self.resolve_session_model(&mut session).await?;
        let root = session.workdir(project);
        let request = BuildAgentRequestServiceRequest {
            session: &session,
            project,
            workdir: root,
            model: &model,
        };
        let turn = match self.ask_model(run, request).await? {
            AgentTurn::Finished(turn) => turn,
            AgentTurn::Stopped(written) => {
                self.save_cut_reply(run, &model, written).await?;
                return Ok(ControlFlow::Break(AgentRunEnd::Stopped));
            }
        };
        if let StopReason::Refusal(reason) = turn.stop {
            // A declined reply is not added to the conversation.
            return Ok(ControlFlow::Break(AgentRunEnd::Declined { reason }));
        }
        run.context_tokens = turn.usage.context_tokens();
        let (message, stop) = self.save_reply(run.session_id, &model, turn).await?;
        self.save_run(run).await?;
        let context = ToolContext {
            project,
            session: &session,
            root,
        };
        self.follow_stop_reason(run, stop, context, &message).await
    }

    /// Builds the request for the next model call and streams the reply.
    async fn ask_model(
        &self,
        run: &AgentRun,
        input: BuildAgentRequestServiceRequest<'_>,
    ) -> Result<AgentTurn, DomainError> {
        let model = input.model;
        let billed_session_id = input.session.visible_id();
        let request = self.deps.build_request.execute(input).await?.request;
        self.deps
            .stream_turn
            .execute(StreamAgentTurnServiceRequest {
                session_id: run.session_id,
                billed_session_id,
                run_id: run.id,
                model,
                request,
            })
            .await
            .map(|response| response.turn)
    }

    /// Gives the session its worktree if it needs one, and saves the files as they are before
    /// the agent works on the prompt, so a rewind to it can put them back; then the hooks for the
    /// start run. A subagent works in its parent's files, for which it was all done.
    async fn prepare_files(&self, run: &AgentRun) -> Result<Project, DomainError> {
        let session = self.session(run.session_id).await?;
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: session.project_id,
            })
            .await?
            .project;
        if session.role() == AgentRole::Subagent {
            return Ok(project);
        }
        let session = self
            .deps
            .worktrees
            .execute(PrepareWorktreeServiceRequest {
                session,
                project: &project,
                start: None,
            })
            .await?
            .session;
        let name = CheckpointName::before_message(session.id, run.prompt_id);
        // Not a git repository, or git failed: the run goes on without a checkpoint.
        self.deps
            .checkpoints
            .execute(SaveCheckpointInput {
                dir: session.workdir(&project),
                name: name.as_str(),
            })
            .await
            .or_log("save the checkpoint of the start of a run");
        self.deps
            .run_hooks
            .execute(RunMomentHooksServiceRequest {
                run_id: run.id,
                session_id: session.id,
                moment: RunMoment::Started,
            })
            .await;
        Ok(project)
    }

    /// The model the session runs on; a session on the default model keeps the one it starts with.
    async fn resolve_session_model(&self, session: &mut Session) -> Result<ModelRef, DomainError> {
        let model = self
            .deps
            .resolve_model
            .execute(ResolveModelServiceRequest {
                session_model: session.model.as_ref(),
            })
            .await?
            .model;
        if session.model.is_none() {
            let request = UpdateSessionServiceRequest {
                session_id: session.id,
                changes: SessionChanges {
                    model: Change::Set(model.clone()),
                    ..SessionChanges::default()
                },
            };
            *session = self.deps.update_session.execute(request).await?.session;
        }
        Ok(model)
    }

    /// Stores the reply (when it has content) under the model that actually wrote it.
    async fn save_reply(
        &self,
        session_id: SessionId,
        model: &ModelRef,
        turn: LlmTurn,
    ) -> Result<(Message, StopReason), DomainError> {
        let served = turn
            .served_by
            .map(|served_by| ModelRef::new(model.provider.clone(), served_by))
            .unwrap_or_else(|| model.clone());
        let message = Message {
            model: Some(served),
            usage: Some(turn.usage),
            provider_state: turn.provider_state,
            ..self.message(session_id, Role::Assistant, turn.blocks)
        };
        if !message.blocks.is_empty() {
            self.add(&message).await?;
        }
        Ok((message, turn.stop))
    }

    /// What the agent had written when the user stopped it stays in the conversation.
    async fn save_cut_reply(
        &self,
        run: &AgentRun,
        model: &ModelRef,
        written: Vec<Block>,
    ) -> Result<(), DomainError> {
        if written.is_empty() {
            return Ok(());
        }
        let message = Message {
            model: Some(model.clone()),
            ..self.message(run.session_id, Role::Assistant, written)
        };
        self.add(&message).await
    }

    /// Runs the requested tools and goes on, or ends the turn. `Break` when the turn is over,
    /// with how it ended.
    async fn follow_stop_reason(
        &self,
        run: &mut AgentRun,
        stop: StopReason,
        context: ToolContext<'_>,
        message: &Message,
    ) -> Result<ControlFlow<AgentRunEnd>, DomainError> {
        let end = match stop {
            StopReason::ToolUse => return self.run_requested_tools(run, context, message).await,
            StopReason::MaxTokens => {
                // Its last call may be incomplete, so none runs.
                let reason = "The reply was cut off before this call was complete, so it did not run.";
                self.close_tool_calls(message, reason).await?;
                AgentRunEnd::OutputLimit
            }
            StopReason::EndTurn | StopReason::Refusal(_) | StopReason::Other(_) => {
                self.close_tool_calls(message, "This call did not run.").await?;
                // A turn that changed files is ready for review; any other waits for the user.
                if stop == StopReason::EndTurn && self.edited_files(run).await? {
                    AgentRunEnd::ReadyForReview
                } else {
                    AgentRunEnd::Replied
                }
            }
        };
        Ok(ControlFlow::Break(end))
    }

    async fn run_requested_tools(
        &self,
        run: &mut AgentRun,
        context: ToolContext<'_>,
        message: &Message,
    ) -> Result<ControlFlow<AgentRunEnd>, DomainError> {
        let turn_end = self
            .deps
            .run_tools
            .execute(RunToolCallsServiceRequest {
                run,
                context,
                message,
            })
            .await?
            .turn_end;
        Ok(match turn_end {
            Some(TurnEnd::PlanPresented) => ControlFlow::Break(AgentRunEnd::PlanPresented),
            Some(TurnEnd::Stopped) => ControlFlow::Break(AgentRunEnd::Stopped),
            None => ControlFlow::Continue(()),
        })
    }

    /// Whether this run changed files, itself or through a subagent.
    async fn edited_files(&self, run: &AgentRun) -> Result<bool, DomainError> {
        let calls = self.deps.tool_calls.list_by_run(run.id).await?;
        Ok(calls.iter().any(ToolCall::edited_files))
    }

    /// Every tool call in the history needs a result, even one that never ran.
    async fn close_tool_calls(&self, message: &Message, reason: &str) -> Result<(), DomainError> {
        let results: Vec<Block> = message
            .tool_uses()
            .map(|(id, _, _)| Block::ToolResult {
                tool_use_id: id.to_string(),
                content: reason.to_string(),
                is_error: true,
            })
            .collect();
        if results.is_empty() {
            return Ok(());
        }
        self.add(&self.message(message.session_id, Role::User, results))
            .await
    }

    // ---- shared

    async fn session(&self, id: SessionId) -> Result<Session, DomainError> {
        self.deps
            .get_session
            .execute(GetSessionServiceRequest { id })
            .await
            .map(|response| response.session)
    }

    async fn save_run(&self, run: &AgentRun) -> Result<(), DomainError> {
        self.deps
            .save_run
            .execute(SaveAgentRunServiceRequest { run })
            .await
    }

    fn message(&self, session_id: SessionId, role: Role, blocks: Vec<Block>) -> Message {
        Message {
            id: MessageId(self.deps.ids.execute()),
            session_id,
            role,
            blocks,
            model: None,
            usage: None,
            provider_state: None,
            created_at: self.deps.clock.execute(),
        }
    }

    /// Adds a message to the conversation and shows it.
    async fn add(&self, message: &Message) -> Result<(), DomainError> {
        self.deps.messages.create(message).await?;
        self.deps
            .events
            .execute(DomainEvent::MessageAdded(message.clone()));
        Ok(())
    }
}

#[cfg(test)]
#[path = "run_agent_service_tests.rs"]
mod tests;
