use crate::request::{
    AuthorizeToolCallServiceRequest, GetSessionServiceRequest, GetToolSubjectServiceRequest, RunMoment,
    RunMomentHooksServiceRequest, SaveAgentRunServiceRequest,
};
use crate::response::AuthorizeToolCallServiceResponse;
use crate::services::GetToolSubjectService;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetSessionService, RunMomentHooksService, SaveAgentRunService};
use cyrano_domain::entities::{
    AgentRun, AgentRunId, PermissionRequest, PermissionRequestId, PermissionRule, PermissionRuleId, Session,
    ToolCall,
};
use cyrano_domain::ports::{
    CurrentTime, EmitEvent, GenerateId, RegisterPermissionRequest, WaitAgentStopped, WaitPermissionDecision,
};
use cyrano_domain::repositories::{
    AgentRunRepository, PermissionRuleRepository, SettingsRepository, ToolCallRepository,
};
use cyrano_domain::request::{EvaluatePermissionServiceRequest, SuggestPatternServiceRequest};
use cyrano_domain::services::{EvaluatePermissionService, SuggestPatternService};
use cyrano_domain::value_objects::{Authorization, DomainEvent, PermissionDecision, ToolCallStatus, Verdict};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`AuthorizeToolCallService`] needs.
pub struct AuthorizeToolCallServiceDeps {
    pub get_session: Arc<GetSessionService>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub settings: Arc<dyn SettingsRepository>,
    pub rules: Arc<dyn PermissionRuleRepository>,
    pub tool_calls: Arc<dyn ToolCallRepository>,
    /// Tool calls waiting on a PermissionCard.
    pub register_permission: Arc<dyn RegisterPermissionRequest>,
    pub wait_permission: Arc<dyn WaitPermissionDecision>,
    pub wait_stopped: Arc<dyn WaitAgentStopped>,
    pub save_run: Arc<SaveAgentRunService>,
    pub run_hooks: Arc<RunMomentHooksService>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Whether a tool call may run under the session's agent mode, the app's permission mode and
/// the allowlist; asks the user when none of them decides.
pub struct AuthorizeToolCallService {
    deps: AuthorizeToolCallServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl AuthorizeToolCallService {
    pub fn new(deps: AuthorizeToolCallServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: AuthorizeToolCallServiceRequest<'a>,
    ) -> Result<AuthorizeToolCallServiceResponse, DomainError> {
        let AuthorizeToolCallServiceRequest { run, call, rules } = request;
        // Either mode may have changed while earlier calls ran.
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id: call.session_id })
            .await?
            .session;
        let permission_mode = self.deps.settings.get().await?.permission_mode;
        let subject = GetToolSubjectService::new()
            .execute(GetToolSubjectServiceRequest {
                name: &call.name,
                input: &call.input,
            })
            .subject;
        let verdict = EvaluatePermissionService::new()
            .execute(EvaluatePermissionServiceRequest {
                kind: call.kind,
                tool: &call.name,
                subject: &subject,
                mode: permission_mode,
                agent_mode: session.agent_mode,
                role: session.role(),
                rules,
            })
            .verdict;
        let authorization = match verdict {
            Verdict::Allow => Authorization::Allowed,
            Verdict::Deny(reason) => Authorization::Denied(reason),
            Verdict::Ask => self.ask_user(run, call, rules, &session, subject).await?,
        };
        Ok(AuthorizeToolCallServiceResponse { authorization })
    }
}

impl AuthorizeToolCallService {
    /// Shows a PermissionCard and waits for the answer (or "Stop").
    async fn ask_user(
        &self,
        run: &mut AgentRun,
        call: &mut ToolCall,
        rules: &mut Vec<PermissionRule>,
        session: &Session,
        subject: String,
    ) -> Result<Authorization, DomainError> {
        call.status = ToolCallStatus::AwaitingPermission;
        self.deps.tool_calls.save(call).await?;
        self.deps
            .events
            .execute(DomainEvent::ToolCallUpdated(call.clone()));
        let request = self.permission_request(session, call, subject);
        let mut parent_run = self.parent_run(&request).await?;
        let waiting: Vec<_> = parent_run.iter_mut().chain([run]).collect();
        let Some(decision) = self.wait_for_decision(waiting, call.run_id, &request).await? else {
            return Ok(Authorization::Stopped);
        };
        if decision == PermissionDecision::AlwaysAllow {
            self.remember_always_allow(&request, rules).await?;
        }
        Ok(if decision.allows() {
            Authorization::Allowed
        } else {
            Authorization::Denied(
                "The user denied this call. Ask what they would prefer, or try another approach.".into(),
            )
        })
    }

    /// For a subagent, the run it works for: it waits too, which is what the user sees. Nothing else
    /// saves it meanwhile, since only one subagent that can ask works at a time.
    async fn parent_run(&self, request: &PermissionRequest) -> Result<Option<AgentRun>, DomainError> {
        if request.subagent.is_none() {
            return Ok(None);
        }
        Ok(self.deps.runs.get_last(request.session_id).await?)
    }

    fn permission_request(&self, session: &Session, call: &ToolCall, subject: String) -> PermissionRequest {
        let rule_pattern = SuggestPatternService::new()
            .execute(SuggestPatternServiceRequest {
                kind: call.kind,
                subject: &subject,
            })
            .pattern;
        PermissionRequest {
            id: PermissionRequestId(self.deps.ids.execute()),
            session_id: session.visible_id(),
            subagent: session.parent_id.map(|_| session.title.clone()),
            tool_call_id: call.id,
            tool: call.name.clone(),
            kind: call.kind,
            summary: subject,
            input: call.input.clone(),
            rule_pattern,
        }
    }

    /// Registers the request, waits for the user's decision, and tells the UI it was answered. The
    /// runs in `waiting` show that they wait, and go on after it.
    /// `None` when the run that asks was stopped first.
    async fn wait_for_decision(
        &self,
        mut waiting: Vec<&mut AgentRun>,
        run_id: AgentRunId,
        request: &PermissionRequest,
    ) -> Result<Option<PermissionDecision>, DomainError> {
        self.deps.register_permission.execute(request.clone());
        for run in &mut waiting {
            run.ask_permission(self.deps.clock.execute())?;
            self.save(run).await?;
        }
        self.deps
            .events
            .execute(DomainEvent::PermissionRequested(request.clone()));
        self.run_hooks_aside(run_id, request);
        let decision = tokio::select! {
            biased;
            () = self.deps.wait_stopped.execute(run_id) => None,
            decision = self.deps.wait_permission.execute(request.id) => decision,
        };
        self.deps.events.execute(DomainEvent::PermissionResolved {
            session_id: request.session_id,
            request_id: request.id,
        });
        if decision.is_some() {
            for run in &mut waiting {
                run.resume(self.deps.clock.execute())?;
                self.save(run).await?;
            }
        }
        Ok(decision)
    }

    /// The user can answer while they run.
    fn run_hooks_aside(&self, run_id: AgentRunId, request: &PermissionRequest) {
        let run_hooks = self.deps.run_hooks.clone();
        let request = RunMomentHooksServiceRequest {
            run_id,
            session_id: request.session_id,
            moment: RunMoment::PermissionRequested(request.clone()),
        };
        tokio::spawn(async move { run_hooks.execute(request).await });
    }

    /// "Always allow": added to the allowlist, and used for the rest of this message's calls.
    async fn remember_always_allow(
        &self,
        request: &PermissionRequest,
        rules: &mut Vec<PermissionRule>,
    ) -> Result<(), DomainError> {
        let rule = PermissionRule {
            id: PermissionRuleId(self.deps.ids.execute()),
            tool: request.tool.clone(),
            pattern: request.rule_pattern.clone(),
            created_at: self.deps.clock.execute(),
        };
        self.deps.rules.create(&rule).await?;
        rules.push(rule);
        Ok(())
    }

    async fn save(&self, run: &AgentRun) -> Result<(), DomainError> {
        self.deps
            .save_run
            .execute(SaveAgentRunServiceRequest { run })
            .await
    }
}

#[cfg(test)]
#[path = "authorize_tool_call_service_tests.rs"]
mod tests;
