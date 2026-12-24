use crate::request::{
    GetProjectServiceRequest, GetSessionServiceRequest, HookToolCall, RunMoment,
    RunMomentHooksServiceRequest, RunPluginHooksServiceRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, GetSessionService, RunPluginHooksService};
use cyrano_domain::entities::SessionId;
use cyrano_domain::ports::WaitAgentStopped;
use cyrano_domain::value_objects::HookEvent;
use cyrano_shared::errors::{DomainError, ErrorKind, OrLog};
use std::sync::Arc;

/// What [`RunMomentHooksService`] needs.
pub struct RunMomentHooksServiceDeps {
    pub get_session: Arc<GetSessionService>,
    pub get_project: Arc<GetProjectService>,
    pub run_hooks: Arc<RunPluginHooksService>,
    pub wait_stopped: Arc<dyn WaitAgentStopped>,
}

/// Runs the hooks for a moment of an agent's run, where the session works. They are left as soon as
/// the user stops the run, and their failures don't change it.
pub struct RunMomentHooksService {
    deps: RunMomentHooksServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl RunMomentHooksService {
    pub fn new(deps: RunMomentHooksServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: RunMomentHooksServiceRequest) {
        let RunMomentHooksServiceRequest {
            run_id,
            session_id,
            moment,
        } = request;
        tokio::select! {
            biased;
            () = self.deps.wait_stopped.execute(run_id) => {}
            result = self.run_hooks(session_id, &moment) => result.or_log("run the hooks of an agent's run"),
        }
    }
}

impl RunMomentHooksService {
    async fn run_hooks(&self, session_id: SessionId, moment: &RunMoment) -> Result<(), DomainError> {
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id: session_id })
            .await?
            .session;
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest {
                id: session.project_id,
            })
            .await?
            .project;
        let (event, tool, env) = Self::describe(moment);
        self.deps
            .run_hooks
            .execute(RunPluginHooksServiceRequest {
                event,
                session: &session,
                root: session.workdir(&project),
                tool,
                env,
            })
            .await
            .map_err(|reason| DomainError::new(ErrorKind::Unavailable, reason))
    }

    /// The event, the tool call it is about, and what else its hooks find in their environment.
    fn describe(moment: &RunMoment) -> (HookEvent, Option<HookToolCall<'_>>, Vec<(String, String)>) {
        match moment {
            RunMoment::Started => (HookEvent::RunStarted, None, Vec::new()),
            RunMoment::PermissionRequested(request) => {
                let tool = HookToolCall {
                    name: &request.tool,
                    input: &request.input,
                };
                (HookEvent::PermissionRequested, Some(tool), Vec::new())
            }
            RunMoment::Ended(end) => {
                let env = vec![("CYRANO_RUN_END".into(), end.as_str().into())];
                (HookEvent::RunEnded, None, env)
            }
        }
    }
}

#[cfg(test)]
#[path = "run_moment_hooks_service_tests.rs"]
mod tests;
