use crate::request::{
    AuthorizeToolCallServiceRequest, ExecuteToolServiceRequest, GetToolKindServiceRequest,
    RunToolCallsServiceRequest, StoreAttachmentsServiceRequest,
};
use crate::response::RunToolCallsServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AuthorizeToolCallService, ExecuteToolService, StoreAttachmentsService};
use crate::services::{GetToolKindService, ToolContext};
use cyrano_domain::entities::{
    AgentRun, Message, MessageId, PermissionRule, SessionId, ToolCall, ToolCallId, ToolOutcome,
};
use cyrano_domain::ports::{CurrentTime, EmitEvent, GenerateId, WaitAgentStopped};
use cyrano_domain::repositories::{MessageRepository, PermissionRuleRepository, ToolCallRepository};
use cyrano_domain::value_objects::{
    Authorization, Block, DomainEvent, Role, SubagentAccess, SubagentTask, ToolCallStatus, ToolKind, TurnEnd,
};
use cyrano_shared::errors::DomainError;
use futures::stream::{self, StreamExt};
use serde_json::Value;
use std::sync::Arc;

/// What [`RunToolCallsService`] needs.
pub struct RunToolCallsServiceDeps {
    pub rules: Arc<dyn PermissionRuleRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    pub messages: Arc<dyn MessageRepository>,
    pub authorize: Arc<AuthorizeToolCallService>,
    pub executor: Arc<ExecuteToolService>,
    pub store_attachments: Arc<StoreAttachmentsService>,
    pub wait_stopped: Arc<dyn WaitAgentStopped>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Runs the tool calls of one assistant message, in order: each is recorded, authorized,
/// run and recorded again. Subagents that only read, called one after another, work at the same
/// time. The results go back to the conversation as one message.
pub struct RunToolCallsService {
    deps: RunToolCallsServiceDeps,
}

/// How many subagents of an agent work at once.
const MAX_PARALLEL_SUBAGENTS: usize = 4;

/// A call as the model wrote it.
#[derive(Clone, Copy)]
struct ToolUse<'a> {
    id: &'a str,
    name: &'a str,
    input: &'a Value,
}

impl ToolUse<'_> {
    fn kind(self) -> ToolKind {
        GetToolKindService::new()
            .execute(GetToolKindServiceRequest { name: self.name })
            .kind
    }

    /// Whether it may run while others do. One that edits works alone, so that no two change the
    /// same files at once.
    fn runs_with_others(self) -> bool {
        self.kind() == ToolKind::Agent
            && SubagentTask::parse(self.input).is_ok_and(|task| task.access == SubagentAccess::Read)
    }
}

#[cfg_attr(test, mockall::automock)]
impl RunToolCallsService {
    pub fn new(deps: RunToolCallsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: RunToolCallsServiceRequest<'a>,
    ) -> Result<RunToolCallsServiceResponse, DomainError> {
        let RunToolCallsServiceRequest {
            run,
            context,
            message,
        } = request;
        let mut rules = self.deps.rules.list().await?;
        let mut results = Vec::new();
        let mut turn_end = None;
        let calls: Vec<_> = message
            .tool_uses()
            .map(|(id, name, input)| ToolUse { id, name, input })
            .collect();
        for group in calls.chunk_by(|call, next| call.runs_with_others() && next.runs_with_others()) {
            let outcomes = if turn_end == Some(TurnEnd::Stopped) {
                let outcome = ToolOutcome::error("Stopped by the user before this call ran.");
                vec![outcome; group.len()]
            } else {
                self.run_group(run, context, &mut rules, group).await?
            };
            for (call, outcome) in group.iter().zip(outcomes) {
                turn_end = outcome.ends_turn.or(turn_end);
                results.push(self.result(context.session.id, call.id, outcome).await);
            }
        }
        let results = Message {
            id: MessageId(self.deps.ids.execute()),
            session_id: context.session.id,
            role: Role::User,
            blocks: results,
            model: None,
            usage: None,
            provider_state: None,
            created_at: self.deps.clock.execute(),
        };
        self.deps.messages.create(&results).await?;
        self.deps.events.execute(DomainEvent::MessageAdded(results));
        Ok(RunToolCallsServiceResponse { turn_end })
    }
}

impl RunToolCallsService {
    /// Runs calls that go together, most often just one. Their outcomes are in the same order.
    async fn run_group(
        &self,
        run: &mut AgentRun,
        context: ToolContext<'_>,
        rules: &mut Vec<PermissionRule>,
        group: &[ToolUse<'_>],
    ) -> Result<Vec<ToolOutcome>, DomainError> {
        let mut running = Vec::new();
        for tool_use in group {
            let mut call = self.start_call(run, *tool_use).await?;
            let authorization = self
                .deps
                .authorize
                .execute(AuthorizeToolCallServiceRequest {
                    run,
                    call: &mut call,
                    rules,
                })
                .await?
                .authorization;
            running.push(self.finish_call(call, authorization, context));
        }
        // All end before an error goes up: a subagent must not go on without its parent.
        let outcomes: Vec<_> = stream::iter(running)
            .buffered(MAX_PARALLEL_SUBAGENTS)
            .collect()
            .await;
        outcomes.into_iter().collect()
    }

    /// What goes back to the conversation. A picture that can't be kept leaves a note.
    async fn result(&self, session_id: SessionId, tool_use_id: &str, outcome: ToolOutcome) -> Block {
        let mut content = outcome.content;
        let mut attachments = Vec::new();
        for image in outcome.images {
            let request = StoreAttachmentsServiceRequest {
                session_id,
                files: vec![image],
            };
            match self.deps.store_attachments.execute(request).await {
                Ok(stored) => attachments.extend(stored.attachments),
                Err(error) => content.push_str(&format!("\n[Image left out: {error}]")),
            }
        }
        Block::ToolResult {
            tool_use_id: tool_use_id.into(),
            content,
            is_error: outcome.is_error,
            attachments,
        }
    }

    /// Runs the call if it may, and records how it ended.
    async fn finish_call(
        &self,
        mut call: ToolCall,
        authorization: Authorization,
        context: ToolContext<'_>,
    ) -> Result<ToolOutcome, DomainError> {
        let outcome = match authorization {
            Authorization::Allowed => self.execute_call(&mut call, context).await?,
            Authorization::Denied(reason) => {
                call.status = ToolCallStatus::Denied;
                ToolOutcome::error(reason)
            }
            Authorization::Stopped => {
                call.status = ToolCallStatus::Denied;
                ToolOutcome::stopped("Stopped by the user.")
            }
        };
        call.output = Some(outcome.content.clone());
        call.meta = outcome.meta.clone();
        call.finished_at = Some(self.deps.clock.execute());
        self.save_call(&call).await?;
        Ok(outcome)
    }

    /// Records a pending tool call so the UI shows it right away.
    async fn start_call(&self, run: &AgentRun, tool_use: ToolUse<'_>) -> Result<ToolCall, DomainError> {
        let call = ToolCall {
            id: ToolCallId(self.deps.ids.execute()),
            session_id: run.session_id,
            run_id: run.id,
            tool_use_id: tool_use.id.to_string(),
            name: tool_use.name.to_string(),
            kind: tool_use.kind(),
            input: tool_use.input.clone(),
            output: None,
            status: ToolCallStatus::Pending,
            meta: Value::Null,
            started_at: self.deps.clock.execute(),
            finished_at: None,
        };
        self.save_call(&call).await?;
        Ok(call)
    }

    /// Runs an allowed call; "Stop" cuts it short. Edits and shell commands refresh the
    /// changes panel.
    async fn execute_call(
        &self,
        call: &mut ToolCall,
        context: ToolContext<'_>,
    ) -> Result<ToolOutcome, DomainError> {
        call.status = ToolCallStatus::Running;
        self.save_call(call).await?;
        let running = self.deps.executor.execute(ExecuteToolServiceRequest {
            id: call.id,
            context,
            name: &call.name,
            input: &call.input,
        });
        let outcome = if call.kind == ToolKind::Agent {
            // A subagent stops with this run, and is waited for: what it was doing to the files is
            // over before the run ends.
            running.await.outcome
        } else {
            tokio::select! {
                // First: once the run is stopped, no call starts.
                biased;
                () = self.deps.wait_stopped.execute(call.run_id) => ToolOutcome::stopped("Stopped by the user while running."),
                response = running => response.outcome,
            }
        };
        call.status = if outcome.is_error {
            ToolCallStatus::Error
        } else {
            ToolCallStatus::Done
        };
        if call.kind.may_change_files() {
            self.deps.events.execute(DomainEvent::ChangesUpdated {
                project_id: context.project.id,
                session_id: Some(context.session.visible_id()),
            });
        }
        Ok(outcome)
    }

    async fn save_call(&self, call: &ToolCall) -> Result<(), DomainError> {
        self.deps.tool_calls.save(call).await?;
        self.deps
            .events
            .execute(DomainEvent::ToolCallUpdated(call.clone()));
        Ok(())
    }
}

#[cfg(test)]
#[path = "run_tool_calls_service_tests.rs"]
mod tests;
