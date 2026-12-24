use super::*;
use crate::response::GetSessionServiceResponse;
use crate::services::{MockGetSessionService, MockRunMomentHooksService, MockSaveAgentRunService};
use cyrano_domain::entities::{AgentRunId, MessageId, ProjectId, Session, SessionId, Settings, ToolCallId};
use cyrano_domain::exceptions::StorageError;
use cyrano_domain::ports::{
    MockCurrentTime, MockEmitEvent, MockGenerateId, MockRegisterPermissionRequest, MockWaitAgentStopped,
    MockWaitPermissionDecision,
};
use cyrano_domain::repositories::{
    MockAgentRunRepository, MockPermissionRuleRepository, MockSettingsRepository, MockToolCallRepository,
};
use cyrano_domain::value_objects::{AgentMode, AgentRunState, PermissionMode, ToolKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use mockall::Sequence;
use serde_json::json;
use std::future::{pending, ready};
use time::{Duration, OffsetDateTime};
use tokio::sync::Notify;
use tokio::time::timeout;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
const RUN: AgentRunId = AgentRunId(Uuid::from_u128(5));
const CARD: PermissionRequestId = PermissionRequestId(Uuid::from_u128(2));
const RULE: PermissionRuleId = PermissionRuleId(Uuid::from_u128(3));
const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH.saturating_add(Duration::HOUR);
/// How long it may take, when something that should end does not.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Default)]
struct Mocks {
    get_session: MockGetSessionService,
    runs: MockAgentRunRepository,
    settings: MockSettingsRepository,
    rules: MockPermissionRuleRepository,
    tool_calls: MockToolCallRepository,
    register_permission: MockRegisterPermissionRequest,
    wait_permission: MockWaitPermissionDecision,
    wait_stopped: MockWaitAgentStopped,
    save_run: MockSaveAgentRunService,
    run_hooks: MockRunMomentHooksService,
    events: MockEmitEvent,
    ids: MockGenerateId,
    clock: MockCurrentTime,
}

impl Mocks {
    fn with_modes(agent_mode: AgentMode, permission_mode: PermissionMode) -> Self {
        let mut mocks = Self::default();
        mocks
            .get_session
            .expect_execute()
            .withf(|request| request.id == SESSION)
            .times(1)
            .returning(move |_| {
                Ok(GetSessionServiceResponse {
                    session: Session {
                        agent_mode,
                        ..session()
                    },
                })
            });
        mocks.settings.expect_get().times(1).returning(move || {
            Ok(Settings {
                permission_mode,
                ..Settings::default()
            })
        });
        mocks
    }

    /// The user is asked, and answers this. The run is not stopped.
    fn with_answer(decision: PermissionDecision) -> Self {
        let mut mocks = Self::with_modes(AgentMode::Agent, PermissionMode::Allowlist);
        mocks.expect_card();
        mocks.expect_run_saved(AgentRunState::Running);
        mocks
            .wait_permission
            .expect_execute()
            .with(eq(CARD))
            .times(1)
            .returning(move |_| Box::pin(ready(Some(decision))));
        mocks
            .wait_stopped
            .expect_execute()
            .returning(|_| Box::pin(pending()));
        mocks
    }

    /// The call is shown waiting, then its card, which goes in the end.
    fn expect_card(&mut self) {
        self.run_hooks.expect_execute().return_const(());
        self.ids.expect_execute().times(1).return_const(CARD.0);
        self.tool_calls
            .expect_save()
            .with(eq(waiting_call()))
            .times(1)
            .returning(|_| Ok(()));
        self.clock.expect_execute().return_const(NOW);
        self.expect_run_saved(AgentRunState::NeedsPermission);
        let mut order = Sequence::new();
        self.expect_event(&mut order, DomainEvent::ToolCallUpdated(waiting_call()));
        self.register_permission
            .expect_execute()
            .with(eq(card()))
            .times(1)
            .in_sequence(&mut order)
            .return_const(());
        self.expect_event(&mut order, DomainEvent::PermissionRequested(card()));
        self.expect_event(
            &mut order,
            DomainEvent::PermissionResolved {
                session_id: SESSION,
                request_id: CARD,
            },
        );
    }

    fn expect_event(&mut self, order: &mut Sequence, event: DomainEvent) {
        self.events
            .expect_execute()
            .with(eq(event))
            .times(1)
            .in_sequence(order)
            .return_const(());
    }

    fn expect_run_saved(&mut self, state: AgentRunState) {
        self.save_run
            .expect_execute()
            .withf(move |request| request.run.id == RUN && request.run.state == state)
            .times(1)
            .returning(|_| Ok(()));
    }

    /// "Always allow" is kept.
    fn expect_rule(&mut self) {
        self.ids.expect_execute().times(1).return_const(RULE.0);
        self.rules
            .expect_create()
            .with(eq(rule()))
            .times(1)
            .returning(|_| Ok(()));
    }

    /// Whether the call may run.
    async fn authorize(
        self,
        call: &mut ToolCall,
        rules: &mut Vec<PermissionRule>,
    ) -> Result<Authorization, DomainError> {
        let service = AuthorizeToolCallService::new(AuthorizeToolCallServiceDeps {
            get_session: Arc::new(self.get_session),
            runs: Arc::new(self.runs),
            settings: Arc::new(self.settings),
            rules: Arc::new(self.rules),
            tool_calls: Arc::new(self.tool_calls),
            register_permission: Arc::new(self.register_permission),
            wait_permission: Arc::new(self.wait_permission),
            wait_stopped: Arc::new(self.wait_stopped),
            save_run: Arc::new(self.save_run),
            run_hooks: Arc::new(self.run_hooks),
            events: Arc::new(self.events),
            ids: Arc::new(self.ids),
            clock: Arc::new(self.clock),
        });
        let mut run = AgentRun {
            state: AgentRunState::Running,
            ..AgentRun::new(RUN, SESSION, MessageId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
        };
        let request = AuthorizeToolCallServiceRequest {
            run: &mut run,
            call,
            rules,
        };
        let response = timeout(LIMIT, service.execute(request)).await.expect("it ends")?;
        Ok(response.authorization)
    }
}

fn session() -> Session {
    Session::new(SESSION, ProjectId(Uuid::nil()), OffsetDateTime::UNIX_EPOCH)
}

/// The model wants to run `cargo test --all`.
fn call() -> ToolCall {
    ToolCall {
        id: ToolCallId(Uuid::from_u128(4)),
        session_id: SESSION,
        run_id: RUN,
        tool_use_id: "1".into(),
        name: "bash".into(),
        kind: ToolKind::Bash,
        input: json!({"command": "cargo test --all"}),
        output: None,
        status: ToolCallStatus::Pending,
        meta: json!(null),
        started_at: OffsetDateTime::UNIX_EPOCH,
        finished_at: None,
    }
}

fn waiting_call() -> ToolCall {
    ToolCall {
        status: ToolCallStatus::AwaitingPermission,
        ..call()
    }
}

/// What the user is asked.
fn card() -> PermissionRequest {
    PermissionRequest {
        id: CARD,
        session_id: SESSION,
        subagent: None,
        tool_call_id: call().id,
        tool: "bash".into(),
        kind: ToolKind::Bash,
        summary: "cargo test --all".into(),
        input: json!({"command": "cargo test --all"}),
        rule_pattern: Some("cargo test".into()),
    }
}

/// What "Always allow" leaves.
fn rule() -> PermissionRule {
    PermissionRule {
        id: RULE,
        tool: "bash".into(),
        pattern: Some("cargo test".into()),
        created_at: NOW,
    }
}

#[tokio::test]
async fn a_call_that_the_modes_or_a_rule_allow_runs_without_asking() {
    for (permission_mode, mut rules) in [
        (PermissionMode::NeverAsk, vec![]),
        (PermissionMode::Allowlist, vec![rule()]),
    ] {
        let mocks = Mocks::with_modes(AgentMode::Agent, permission_mode);

        let authorization = mocks.authorize(&mut call(), &mut rules).await;

        assert_eq!(authorization, Ok(Authorization::Allowed), "{permission_mode}");
    }
}

#[tokio::test]
async fn a_call_that_the_agent_mode_does_not_offer_is_refused_without_asking() {
    let mocks = Mocks::with_modes(AgentMode::Ask, PermissionMode::NeverAsk);
    let mut edit = ToolCall {
        name: "edit_file".into(),
        kind: ToolKind::Edit,
        ..call()
    };

    let authorization = mocks.authorize(&mut edit, &mut vec![]).await;

    let Ok(Authorization::Denied(reason)) = authorization else {
        panic!("{authorization:?}");
    };
    assert!(reason.contains("not available in ask mode"), "{reason}");
}

#[tokio::test]
async fn a_call_that_the_user_allows_runs() {
    let mocks = Mocks::with_answer(PermissionDecision::Allow);
    let (mut call, mut rules) = (call(), vec![]);

    let authorization = mocks.authorize(&mut call, &mut rules).await;

    assert_eq!(authorization, Ok(Authorization::Allowed));
    assert_eq!(call, waiting_call());
    assert_eq!(rules, []);
}

/// The user could answer right away, or be away: here the answer comes once the hooks have run.
#[tokio::test]
async fn the_hooks_for_it_run_while_the_user_is_asked() {
    let mut mocks = Mocks::with_modes(AgentMode::Agent, PermissionMode::Allowlist);
    mocks.expect_card();
    mocks.expect_run_saved(AgentRunState::Running);
    let hooks_ran = Arc::new(Notify::new());
    let answer = hooks_ran.clone();
    mocks.run_hooks = MockRunMomentHooksService::default();
    mocks
        .run_hooks
        .expect_execute()
        .with(eq(RunMomentHooksServiceRequest {
            run_id: RUN,
            session_id: SESSION,
            moment: RunMoment::PermissionRequested(card()),
        }))
        .times(1)
        .returning(move |_| hooks_ran.notify_one());
    mocks.wait_permission.expect_execute().return_once(move |_| {
        Box::pin(async move {
            answer.notified().await;
            Some(PermissionDecision::Allow)
        })
    });
    mocks
        .wait_stopped
        .expect_execute()
        .returning(|_| Box::pin(pending()));

    let authorization = mocks.authorize(&mut call(), &mut vec![]).await;

    assert_eq!(authorization, Ok(Authorization::Allowed));
}

#[tokio::test]
async fn a_call_that_the_user_denies_says_so() {
    let mocks = Mocks::with_answer(PermissionDecision::Deny);
    let mut rules = vec![];

    let authorization = mocks.authorize(&mut call(), &mut rules).await;

    let Ok(Authorization::Denied(reason)) = authorization else {
        panic!("{authorization:?}");
    };
    assert!(reason.contains("The user denied this call."), "{reason}");
    assert_eq!(rules, []);
}

#[tokio::test]
async fn always_allow_leaves_a_rule_for_this_message_and_the_next_ones() {
    let mut mocks = Mocks::with_answer(PermissionDecision::AlwaysAllow);
    mocks.expect_rule();
    let mut rules = vec![];

    let authorization = mocks.authorize(&mut call(), &mut rules).await;

    assert_eq!(authorization, Ok(Authorization::Allowed));
    assert_eq!(rules, [rule()]);
}

#[tokio::test]
async fn a_rule_that_is_not_stored_does_not_count() {
    let mut mocks = Mocks::with_answer(PermissionDecision::AlwaysAllow);
    mocks.ids.expect_execute().times(1).return_const(RULE.0);
    mocks
        .rules
        .expect_create()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));
    let mut rules = vec![];

    let error = mocks.authorize(&mut call(), &mut rules).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
    assert_eq!(rules, []);
}

/// The run is ending: the session does not go back to work, but the card goes.
#[tokio::test]
async fn stop_answers_for_the_user() {
    let mut mocks = Mocks::with_modes(AgentMode::Agent, PermissionMode::Allowlist);
    mocks.expect_card();
    mocks
        .wait_permission
        .expect_execute()
        .returning(|_| Box::pin(pending()));
    mocks
        .wait_stopped
        .expect_execute()
        .with(eq(RUN))
        .times(1)
        .returning(|_| Box::pin(ready(())));

    let authorization = mocks.authorize(&mut call(), &mut vec![]).await;

    assert_eq!(authorization, Ok(Authorization::Stopped));
}

/// Its session's requests are dropped when the run ends.
#[tokio::test]
async fn a_card_dropped_without_an_answer_is_a_stop() {
    let mut mocks = Mocks::with_modes(AgentMode::Agent, PermissionMode::Allowlist);
    mocks.expect_card();
    mocks
        .wait_permission
        .expect_execute()
        .times(1)
        .returning(|_| Box::pin(ready(None)));
    mocks
        .wait_stopped
        .expect_execute()
        .returning(|_| Box::pin(pending()));

    let authorization = mocks.authorize(&mut call(), &mut vec![]).await;

    assert_eq!(authorization, Ok(Authorization::Stopped));
}

#[tokio::test]
async fn a_call_that_can_not_be_saved_as_waiting_shows_no_card() {
    let mut mocks = Mocks::with_modes(AgentMode::Agent, PermissionMode::Allowlist);
    mocks
        .tool_calls
        .expect_save()
        .times(1)
        .returning(|_| Err(StorageError::unavailable("disk full")));

    let error = mocks.authorize(&mut call(), &mut vec![]).await.unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unavailable);
}

/// The call is made by a subagent, "Fix tests", that works for this session and run.
fn asked_by_subagent(parent: SessionId, parent_run: AgentRunId) -> Mocks {
    let mut mocks = Mocks::default();
    let subagent = Session {
        parent_id: Some(parent),
        title: "Fix tests".into(),
        ..session()
    };
    mocks
        .get_session
        .expect_execute()
        .times(1)
        .return_once(|_| Ok(GetSessionServiceResponse { session: subagent }));
    mocks.settings.expect_get().returning(|| Ok(Settings::default()));
    let run = AgentRun {
        state: AgentRunState::Running,
        ..AgentRun::new(parent_run, parent, MessageId(Uuid::nil()), NOW)
    };
    mocks
        .runs
        .expect_get_last()
        .with(eq(parent))
        .times(1)
        .return_once(|_| Ok(Some(run)));
    mocks
}

/// The user sees it in the session the subagent works for, which waits with it.
#[tokio::test]
async fn a_subagent_asks_in_the_session_of_its_parent() {
    let (parent, parent_run) = (SessionId(Uuid::from_u128(8)), AgentRunId(Uuid::from_u128(9)));
    let mut mocks = asked_by_subagent(parent, parent_run);
    mocks.ids.expect_execute().times(1).return_const(CARD.0);
    mocks.clock.expect_execute().return_const(NOW);
    mocks.tool_calls.expect_save().times(1).returning(|_| Ok(()));
    mocks.events.expect_execute().return_const(());
    mocks.run_hooks.expect_execute().return_const(());
    let shown = PermissionRequest {
        session_id: parent,
        subagent: Some("Fix tests".into()),
        ..card()
    };
    mocks
        .register_permission
        .expect_execute()
        .with(eq(shown))
        .times(1)
        .return_const(());
    expect_both_wait_and_go_on(&mut mocks.save_run, [RUN, parent_run]);
    mocks
        .wait_permission
        .expect_execute()
        .returning(|_| Box::pin(ready(Some(PermissionDecision::Allow))));
    mocks
        .wait_stopped
        .expect_execute()
        .returning(|_| Box::pin(pending()));

    let authorization = mocks.authorize(&mut call(), &mut vec![]).await;

    assert_eq!(authorization, Ok(Authorization::Allowed));
}

fn expect_both_wait_and_go_on(save_run: &mut MockSaveAgentRunService, runs: [AgentRunId; 2]) {
    for id in runs {
        for state in [AgentRunState::NeedsPermission, AgentRunState::Running] {
            save_run
                .expect_execute()
                .withf(move |request| request.run.id == id && request.run.state == state)
                .times(1)
                .returning(|_| Ok(()));
        }
    }
}
