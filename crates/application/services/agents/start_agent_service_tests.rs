use super::*;
use crate::response::RunAgentServiceResponse;
use crate::services::{
    MockEndAgentRunService, MockRunAgentService, MockRunMomentHooksService, MockSaveAgentRunService,
};
use cyrano_domain::entities::{MessageId, SessionId, Settings};
use cyrano_domain::exceptions::{StorageError, StorageResult};
use cyrano_domain::ports::{
    MockClaimAgentSlot, MockCurrentTime, MockEmitEvent, MockGenerateId, MockReleaseAgentSlot,
    MockWaitAgentSlot,
};
use cyrano_domain::repositories::{MockAgentRunRepository, MockSettingsRepository};
use cyrano_domain::value_objects::Role;
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use time::OffsetDateTime;
use tokio::sync::mpsc;
use tokio::time::timeout;
use uuid::Uuid;

const RUN: AgentRunId = AgentRunId(Uuid::from_u128(1));
const SESSION: SessionId = SessionId(Uuid::from_u128(2));
const PROMPT: MessageId = MessageId(Uuid::from_u128(3));
const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;
/// How long a run has to end.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// What happens to the run.
#[derive(Debug, Clone, PartialEq)]
enum Step {
    /// Stored with its prompt, in this state.
    Created(AgentRunState),
    /// The user sees the prompt.
    PromptShown,
    /// The user sees the run.
    Shown,
    /// In the queue, with this many slots.
    Waited(usize),
    Saved(AgentRunState),
    Ran,
    /// The hooks for this moment ran.
    Hooked(RunMoment),
    Ended(AgentRunEnd),
    Freed,
}

/// Most of it happens in a task of its own, where a mock that panics would go unnoticed: the
/// mocks note each call, and the tests compare them all, in order.
type Steps = mpsc::UnboundedSender<Step>;

struct Mocks {
    runner: MockRunAgentService,
    save_run: MockSaveAgentRunService,
    end_run: MockEndAgentRunService,
    run_hooks: MockRunMomentHooksService,
    runs: MockAgentRunRepository,
    settings: MockSettingsRepository,
    claim_slot: MockClaimAgentSlot,
    wait_slot: MockWaitAgentSlot,
    release_slot: MockReleaseAgentSlot,
    events: MockEmitEvent,
    steps: Steps,
    happened: mpsc::UnboundedReceiver<Step>,
}

impl Mocks {
    /// Seven agents may work at once, and all goes well. Who asks for a slot gets this.
    fn with_claim(claim: AgentSlotClaim) -> Self {
        let mut mocks = Self::without_settings();
        mocks.settings.expect_get().times(1).returning(|| {
            Ok(Settings {
                max_parallel_agents: 7,
                ..Settings::default()
            })
        });
        mocks
            .claim_slot
            .expect_execute()
            .with(eq(ClaimAgentSlotInput {
                run_id: RUN,
                max_parallel: 7,
            }))
            .times(1)
            .return_const(claim);
        mocks
    }

    fn without_settings() -> Self {
        let (steps, happened) = mpsc::unbounded_channel();
        Self {
            runner: runner(steps.clone(), Some(AgentRunEnd::Replied)),
            save_run: save_run(steps.clone(), Ok(())),
            end_run: end_run(steps.clone()),
            run_hooks: run_hooks(steps.clone()),
            runs: runs(steps.clone(), Ok(())),
            settings: MockSettingsRepository::default(),
            claim_slot: MockClaimAgentSlot::default(),
            wait_slot: wait_slot(steps.clone(), true),
            release_slot: release_slot(steps.clone()),
            events: events(steps.clone()),
            steps,
            happened,
        }
    }

    /// Starts the agent: what came of it, and all that happened until its run was over.
    async fn start(self) -> (Result<(), DomainError>, Vec<Step>) {
        let (mut ids, mut clock) = (MockGenerateId::default(), MockCurrentTime::default());
        ids.expect_execute().return_const(RUN.0);
        clock.expect_execute().return_const(NOW);
        let service = StartAgentService::new(StartAgentServiceDeps {
            runner: Arc::new(self.runner),
            save_run: Arc::new(self.save_run),
            end_run: Arc::new(self.end_run),
            run_hooks: Arc::new(self.run_hooks),
            runs: Arc::new(self.runs),
            settings: Arc::new(self.settings),
            claim_slot: Arc::new(self.claim_slot),
            wait_slot: Arc::new(self.wait_slot),
            release_slot: Arc::new(self.release_slot),
            events: Arc::new(self.events),
            ids: Arc::new(ids),
            clock: Arc::new(clock),
        });
        let result = service
            .execute(StartAgentServiceRequest {
                prompt: prompt(),
                context_tokens: 42,
            })
            .await;
        // The steps end when nothing holds the mocks any more: the run is over.
        drop((service, self.steps));
        let mut happened = self.happened;
        let mut all = Vec::new();
        let until_over = async {
            while let Some(step) = happened.recv().await {
                all.push(step);
            }
        };
        timeout(LIMIT, until_over).await.expect("the run ends");
        (result, all)
    }
}

fn prompt() -> Message {
    Message {
        id: PROMPT,
        session_id: SESSION,
        role: Role::User,
        blocks: vec![],
        model: None,
        usage: None,
        provider_state: None,
        created_at: NOW,
    }
}

/// A run that ends like this, or crashes.
fn runner(steps: Steps, end: Option<AgentRunEnd>) -> MockRunAgentService {
    let mut runner = MockRunAgentService::default();
    runner.expect_execute().returning(move |request| {
        assert_eq!((request.run.id, request.run.started_at), (RUN, Some(NOW)));
        steps.send(Step::Ran).unwrap();
        let end = end.clone().expect("the run crashes");
        RunAgentServiceResponse { end }
    });
    runner
}

fn save_run(steps: Steps, saved: Result<(), DomainError>) -> MockSaveAgentRunService {
    let mut save_run = MockSaveAgentRunService::default();
    save_run.expect_execute().returning(move |request| {
        steps.send(Step::Saved(request.run.state.clone())).unwrap();
        saved.clone()
    });
    save_run
}

fn end_run(steps: Steps) -> MockEndAgentRunService {
    let mut end_run = MockEndAgentRunService::default();
    end_run.expect_execute().returning(move |request| {
        assert_eq!(request.run_id, RUN);
        steps.send(Step::Ended(request.end)).unwrap();
        Ok(())
    });
    end_run
}

fn run_hooks(steps: Steps) -> MockRunMomentHooksService {
    let mut run_hooks = MockRunMomentHooksService::default();
    run_hooks.expect_execute().returning(move |request| {
        assert_eq!((request.run_id, request.session_id), (RUN, SESSION));
        steps.send(Step::Hooked(request.moment)).unwrap();
    });
    run_hooks
}

/// The run answers the prompt, and starts from what the conversation took up.
fn runs(steps: Steps, created: StorageResult<()>) -> MockAgentRunRepository {
    let mut runs = MockAgentRunRepository::default();
    runs.expect_create()
        .withf(|run, prompt_of_run| {
            (run.id, run.session_id, run.prompt_id) == (RUN, SESSION, PROMPT)
                && run.context_tokens == 42
                && *prompt_of_run == prompt()
        })
        .returning(move |run, _| {
            steps.send(Step::Created(run.state.clone())).unwrap();
            created.clone()
        });
    runs
}

fn wait_slot(steps: Steps, acquired: bool) -> MockWaitAgentSlot {
    let mut wait_slot = MockWaitAgentSlot::default();
    wait_slot.expect_execute().returning(move |input| {
        assert_eq!(input.run_id, RUN);
        steps.send(Step::Waited(input.max_parallel)).unwrap();
        acquired
    });
    wait_slot
}

fn release_slot(steps: Steps) -> MockReleaseAgentSlot {
    let mut release_slot = MockReleaseAgentSlot::default();
    release_slot
        .expect_execute()
        .with(eq(RUN))
        .returning(move |_| steps.send(Step::Freed).unwrap());
    release_slot
}

fn events(steps: Steps) -> MockEmitEvent {
    let mut events = MockEmitEvent::default();
    events.expect_execute().returning(move |event| {
        let step = match event {
            DomainEvent::MessageAdded(message) if message == prompt() => Step::PromptShown,
            DomainEvent::AgentRunUpdated(run) if run.id == RUN => Step::Shown,
            other => panic!("{other:?}"),
        };
        steps.send(step).unwrap();
    });
    events
}

#[tokio::test]
async fn with_a_free_slot_the_agent_runs_at_once() {
    let mocks = Mocks::with_claim(AgentSlotClaim::Running);

    let (result, steps) = mocks.start().await;

    assert_eq!(result, Ok(()));
    let expected = [
        Step::Created(AgentRunState::Running),
        Step::PromptShown,
        Step::Shown,
        Step::Ran,
        Step::Hooked(RunMoment::Ended(AgentRunEnd::Replied)),
        Step::Ended(AgentRunEnd::Replied),
    ];
    assert_eq!(steps, expected);
}

#[tokio::test]
async fn without_a_free_slot_the_agent_waits_for_one_and_then_runs() {
    let mocks = Mocks::with_claim(AgentSlotClaim::Queued);

    let (result, steps) = mocks.start().await;

    assert_eq!(result, Ok(()));
    let expected = [
        Step::Created(AgentRunState::Queued),
        Step::PromptShown,
        Step::Shown,
        Step::Waited(7),
        Step::Saved(AgentRunState::Running),
        Step::Ran,
        Step::Hooked(RunMoment::Ended(AgentRunEnd::Replied)),
        Step::Ended(AgentRunEnd::Replied),
    ];
    assert_eq!(steps, expected);
}

/// The user knows: they stopped it.
#[tokio::test]
async fn a_run_that_the_user_stopped_runs_no_hooks_at_its_end() {
    let mut mocks = Mocks::with_claim(AgentSlotClaim::Running);
    mocks.runner = runner(mocks.steps.clone(), Some(AgentRunEnd::Stopped));

    let (_, steps) = mocks.start().await;

    assert_eq!(steps[3..], [Step::Ran, Step::Ended(AgentRunEnd::Stopped)]);
}

#[tokio::test]
async fn a_run_stopped_in_the_queue_ends_without_running() {
    let mut mocks = Mocks::with_claim(AgentSlotClaim::Queued);
    mocks.wait_slot = wait_slot(mocks.steps.clone(), false);

    let (_, steps) = mocks.start().await;

    assert_eq!(steps[3..], [Step::Waited(7), Step::Ended(AgentRunEnd::Stopped)]);
}

/// The user would see it queued while it works.
#[tokio::test]
async fn a_run_that_can_not_show_that_it_started_fails() {
    let mut mocks = Mocks::with_claim(AgentSlotClaim::Queued);
    let full = StorageError::unavailable("disk full");
    mocks.save_run = save_run(mocks.steps.clone(), Err(full.into()));

    let (_, steps) = mocks.start().await;

    let end = AgentRunEnd::Failed {
        message: "storage failed: disk full".into(),
    };
    let expected = [
        Step::Saved(AgentRunState::Running),
        Step::Hooked(RunMoment::Ended(end.clone())),
        Step::Ended(end),
    ];
    assert_eq!(steps[4..], expected);
}

/// Or it would look at work, and its slot be taken, until the app restarts.
#[tokio::test]
async fn a_run_that_crashes_ends_as_failed() {
    let mut mocks = Mocks::with_claim(AgentSlotClaim::Running);
    mocks.runner = runner(mocks.steps.clone(), None);

    let (result, steps) = mocks.start().await;

    assert_eq!(result, Ok(()));
    let [Step::Ran, Step::Hooked(_), Step::Ended(AgentRunEnd::Failed { message })] = &steps[3..] else {
        panic!("{steps:?}");
    };
    assert!(message.contains("panicked"), "{message}");
}

/// The user still has the prompt, and nothing is left of it.
#[tokio::test]
async fn a_run_that_can_not_be_stored_gives_its_slot_back_and_shows_nothing() {
    let mut mocks = Mocks::with_claim(AgentSlotClaim::Running);
    let clash = StorageError::Conflict("another run".into());
    mocks.runs = runs(mocks.steps.clone(), Err(clash));

    let (result, steps) = mocks.start().await;

    assert_eq!(result.unwrap_err().kind, ErrorKind::Conflict);
    assert_eq!(steps, [Step::Created(AgentRunState::Running), Step::Freed]);
}

#[tokio::test]
async fn without_the_settings_no_slot_is_taken() {
    let mut mocks = Mocks::without_settings();
    mocks
        .settings
        .expect_get()
        .times(1)
        .returning(|| Err(StorageError::unavailable("disk full")));

    let (result, steps) = mocks.start().await;

    assert_eq!(result.unwrap_err().kind, ErrorKind::Unavailable);
    assert_eq!(steps, []);
}
