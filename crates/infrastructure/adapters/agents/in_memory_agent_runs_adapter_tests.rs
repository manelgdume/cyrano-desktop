use super::*;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use uuid::Uuid;

/// How long something that must happen may take.
const LIMIT: Duration = Duration::from_secs(10);

fn run(number: u128) -> AgentRunId {
    AgentRunId(Uuid::from_u128(number))
}

/// With one agent at work at once.
fn claim(runs: &InMemoryAgentRunsAdapter, run_id: AgentRunId) -> AgentSlotClaim {
    let max_parallel = 1;
    ClaimAgentSlot::execute(runs, ClaimAgentSlotInput { run_id, max_parallel })
}

async fn wait_slot(runs: &InMemoryAgentRunsAdapter, run_id: AgentRunId) -> bool {
    let max_parallel = 1;
    WaitAgentSlot::execute(runs, WaitAgentSlotInput { run_id, max_parallel }).await
}

/// Stops these runs, meanwhile.
fn stop(runs: &Arc<InMemoryAgentRunsAdapter>, ids: Vec<AgentRunId>) -> JoinHandle<usize> {
    let runs = runs.clone();
    tokio::spawn(async move { StopAgentRuns::execute(runs.as_ref(), ids).await })
}

/// Waits for that run to be asked to stop.
async fn wait_stopped(runs: &InMemoryAgentRunsAdapter, run_id: AgentRunId) {
    timeout(LIMIT, WaitAgentStopped::execute(runs, run_id))
        .await
        .expect("it is asked to stop");
}

#[tokio::test]
async fn a_queued_run_starts_when_a_slot_frees() {
    let runs = Arc::new(InMemoryAgentRunsAdapter::new());
    assert_eq!(claim(&runs, run(1)), AgentSlotClaim::Running);
    assert_eq!(claim(&runs, run(2)), AgentSlotClaim::Queued);
    let waiter = {
        let runs = runs.clone();
        tokio::spawn(async move { wait_slot(&runs, run(2)).await })
    };

    ReleaseAgentSlot::execute(runs.as_ref(), run(1));

    let acquired = timeout(LIMIT, waiter).await.expect("it starts").unwrap();
    assert!(acquired);
}

#[tokio::test]
async fn whoever_stops_a_run_waits_until_it_has_ended() {
    let runs = Arc::new(InMemoryAgentRunsAdapter::new());
    claim(&runs, run(1));

    let stopping = stop(&runs, vec![run(1)]);
    wait_stopped(&runs, run(1)).await;
    assert!(!stopping.is_finished());
    ReleaseAgentSlot::execute(runs.as_ref(), run(1));

    let stopped = timeout(LIMIT, stopping).await.expect("it has ended").unwrap();
    assert_eq!(stopped, 1);
}

#[tokio::test]
async fn a_run_stopped_in_the_queue_does_not_get_a_slot() {
    let runs = Arc::new(InMemoryAgentRunsAdapter::new());
    claim(&runs, run(1));
    claim(&runs, run(2));
    let stopping = stop(&runs, vec![run(2)]);

    let acquired = timeout(LIMIT, wait_slot(&runs, run(2)))
        .await
        .expect("it leaves the queue");
    ReleaseAgentSlot::execute(runs.as_ref(), run(2));

    assert!(!acquired);
    assert_eq!(stopping.await.unwrap(), 1);
}

/// It had ended by itself.
#[tokio::test]
async fn a_run_that_is_not_going_has_nothing_to_stop() {
    let runs = Arc::new(InMemoryAgentRunsAdapter::new());
    claim(&runs, run(1));
    ReleaseAgentSlot::execute(runs.as_ref(), run(1));

    let stopped = timeout(LIMIT, stop(&runs, vec![run(1)])).await;

    assert_eq!(stopped.expect("it does not wait").unwrap(), 0);
}

fn register_subagent(runs: &InMemoryAgentRunsAdapter, run_id: AgentRunId, parent_run_id: AgentRunId) {
    let input = RegisterSubagentRunInput {
        run_id,
        parent_run_id,
    };
    RegisterSubagentRun::execute(runs, input);
}

#[tokio::test]
async fn a_subagent_stops_with_its_parent() {
    let runs = Arc::new(InMemoryAgentRunsAdapter::new());
    claim(&runs, run(1));
    register_subagent(&runs, run(2), run(1));

    let stopping = stop(&runs, vec![run(1)]);
    wait_stopped(&runs, run(2)).await;
    ReleaseAgentSlot::execute(runs.as_ref(), run(2));
    ReleaseAgentSlot::execute(runs.as_ref(), run(1));

    let stopped = timeout(LIMIT, stopping).await.expect("it has ended").unwrap();
    assert_eq!(stopped, 1);
}

#[tokio::test]
async fn a_subagent_of_a_run_that_was_stopped_or_is_over_starts_stopped() {
    let runs = Arc::new(InMemoryAgentRunsAdapter::new());
    claim(&runs, run(1));
    let stopping = stop(&runs, vec![run(1)]);
    wait_stopped(&runs, run(1)).await;

    register_subagent(&runs, run(2), run(1));
    register_subagent(&runs, run(3), run(9));

    wait_stopped(&runs, run(2)).await;
    wait_stopped(&runs, run(3)).await;
    ReleaseAgentSlot::execute(runs.as_ref(), run(1));
    assert_eq!(stopping.await.unwrap(), 1);
}

/// Otherwise an agent with the only slot would wait for ever for its own subagent.
#[tokio::test]
async fn a_subagent_takes_no_slot() {
    let runs = InMemoryAgentRunsAdapter::new();
    register_subagent(&runs, run(2), run(1));

    assert_eq!(claim(&runs, run(3)), AgentSlotClaim::Running);
}
