use super::*;
use crate::response::{GetProjectServiceResponse, GetSessionServiceResponse};
use crate::services::{MockGetProjectService, MockGetSessionService, MockRunPluginHooksService};
use cyrano_domain::entities::{
    AgentRunId, PermissionRequest, PermissionRequestId, Project, ProjectId, Session, ToolCallId,
};
use cyrano_domain::ports::MockWaitAgentStopped;
use cyrano_domain::value_objects::{AgentRunEnd, ToolKind};
use mockall::predicate::eq;
use serde_json::json;
use std::future::{pending, ready};
use time::OffsetDateTime;
use uuid::Uuid;

const RUN: AgentRunId = AgentRunId(Uuid::from_u128(1));
const SESSION: SessionId = SessionId(Uuid::from_u128(2));
const PROJECT: ProjectId = ProjectId(Uuid::from_u128(3));

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    get_project: MockGetProjectService,
    run_hooks: MockRunPluginHooksService,
    wait_stopped: MockWaitAgentStopped,
}

impl Mocks {
    /// The run is not stopped, and its session works in `/wt/a`.
    fn at_work() -> Self {
        let mut mocks = Self::default();
        mocks
            .wait_stopped
            .expect_execute()
            .with(eq(RUN))
            .returning(|_| Box::pin(pending()));
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .returning(|_| Ok(GetSessionServiceResponse { session: session() }));
        mocks
            .get_project
            .expect_execute()
            .withf(|request| request.id == PROJECT)
            .returning(|_| {
                let project = Project::new(PROJECT, "app", "/code/app", OffsetDateTime::UNIX_EPOCH).unwrap();
                Ok(GetProjectServiceResponse { project })
            });
        mocks
    }

    async fn run(self, moment: RunMoment) {
        let service = RunMomentHooksService::new(RunMomentHooksServiceDeps {
            get_session: Arc::new(self.get_session),
            get_project: Arc::new(self.get_project),
            run_hooks: Arc::new(self.run_hooks),
            wait_stopped: Arc::new(self.wait_stopped),
        });
        service
            .execute(RunMomentHooksServiceRequest {
                run_id: RUN,
                session_id: SESSION,
                moment,
            })
            .await;
    }
}

fn session() -> Session {
    Session {
        worktree_path: Some("/wt/a".into()),
        ..Session::new(SESSION, PROJECT, OffsetDateTime::UNIX_EPOCH)
    }
}

fn card() -> PermissionRequest {
    PermissionRequest {
        id: PermissionRequestId(Uuid::nil()),
        session_id: SESSION,
        subagent: None,
        tool_call_id: ToolCallId(Uuid::nil()),
        tool: "bash".into(),
        kind: ToolKind::Bash,
        summary: "make".into(),
        input: json!({"command": "make"}),
        rule_pattern: None,
    }
}

/// Whatever comes of them.
#[tokio::test]
async fn each_moment_has_its_hooks_where_the_session_works() {
    let ended = [("CYRANO_RUN_END".to_string(), "ready_for_review".to_string())];
    for (moment, event, tool, env) in [
        (RunMoment::Started, HookEvent::RunStarted, None, &[][..]),
        (
            RunMoment::PermissionRequested(card()),
            HookEvent::PermissionRequested,
            Some(("bash", json!({"command": "make"}))),
            &[],
        ),
        (
            RunMoment::Ended(AgentRunEnd::ReadyForReview),
            HookEvent::RunEnded,
            None,
            &ended,
        ),
    ] {
        let env = env.to_vec();
        let mut mocks = Mocks::at_work();
        mocks
            .run_hooks
            .expect_execute()
            .withf(move |request| {
                let of = request.tool.map(|tool| (tool.name, tool.input.clone()));
                (request.event, request.root) == (event, "/wt/a")
                    && *request.session == session()
                    && of == tool
                    && request.env == env
            })
            .times(1)
            .returning(|_| Err("the hooks could not be read".into()));

        mocks.run(moment).await;
    }
}

#[tokio::test]
async fn a_run_that_was_stopped_runs_no_hooks() {
    let mut mocks = Mocks::default();
    mocks
        .wait_stopped
        .expect_execute()
        .with(eq(RUN))
        .times(1)
        .returning(|_| Box::pin(ready(())));

    mocks.run(RunMoment::Started).await;
}
