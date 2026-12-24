use async_trait::async_trait;
use cyrano_domain::entities::AgentRunId;
use cyrano_domain::ports::{
    ClaimAgentSlot, ClaimAgentSlotInput, RegisterSubagentRun, RegisterSubagentRunInput, ReleaseAgentSlot,
    StopAgentRuns, WaitAgentSlot, WaitAgentSlotInput, WaitAgentStopped,
};
use cyrano_domain::value_objects::AgentSlotClaim;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use tokio::sync::{watch, Notify};

struct Going {
    /// Whether it was asked to stop. Dropping it tells whoever stopped the run that it has ended.
    stopped: watch::Sender<bool>,
    /// For a subagent, the run it works for.
    parent: Option<AgentRunId>,
}

#[derive(Default)]
struct Runs {
    going: HashMap<AgentRunId, Going>,
    running: Vec<AgentRunId>,
    queue: VecDeque<AgentRunId>,
}

/// What of the agent runs only matters while the app is open: which have a slot, which wait for
/// one and which were asked to stop. How each is doing is stored in its repository.
#[derive(Default)]
pub struct InMemoryAgentRunsAdapter {
    runs: Mutex<Runs>,
    freed: Notify,
}

impl InMemoryAgentRunsAdapter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks the runs to stop, all at once, and with each its subagents. Gives what tells when each
    /// has ended: none does before its subagents.
    fn ask_to_stop(&self, run_ids: &[AgentRunId]) -> Vec<watch::Receiver<bool>> {
        let runs = self.runs.lock().unwrap();
        for (id, run) in &runs.going {
            if run_ids.contains(id) || run.parent.is_some_and(|parent| run_ids.contains(&parent)) {
                run.stopped.send_replace(true);
            }
        }
        let ends = run_ids
            .iter()
            .filter_map(|id| runs.going.get(id))
            .map(|run| run.stopped.subscribe())
            .collect();
        self.freed.notify_waiters();
        ends
    }
}

impl ClaimAgentSlot for InMemoryAgentRunsAdapter {
    fn execute(&self, input: ClaimAgentSlotInput) -> AgentSlotClaim {
        let mut runs = self.runs.lock().unwrap();
        let going = Going {
            stopped: watch::channel(false).0,
            parent: None,
        };
        runs.going.insert(input.run_id, going);
        if runs.running.len() < input.max_parallel && runs.queue.is_empty() {
            runs.running.push(input.run_id);
            AgentSlotClaim::Running
        } else {
            runs.queue.push_back(input.run_id);
            AgentSlotClaim::Queued
        }
    }
}

impl RegisterSubagentRun for InMemoryAgentRunsAdapter {
    fn execute(&self, input: RegisterSubagentRunInput) {
        let RegisterSubagentRunInput {
            run_id,
            parent_run_id,
        } = input;
        let mut runs = self.runs.lock().unwrap();
        // One started just after its parent was stopped, or was over, must not go on alone.
        let stopped = runs
            .going
            .get(&parent_run_id)
            .is_none_or(|parent| *parent.stopped.borrow());
        let going = Going {
            stopped: watch::channel(stopped).0,
            parent: Some(parent_run_id),
        };
        runs.going.insert(run_id, going);
    }
}

#[async_trait]
impl WaitAgentSlot for InMemoryAgentRunsAdapter {
    async fn execute(&self, input: WaitAgentSlotInput) -> bool {
        loop {
            let freed = self.freed.notified();
            tokio::pin!(freed);
            freed.as_mut().enable();
            {
                let mut runs = self.runs.lock().unwrap();
                let stopped = runs
                    .going
                    .get(&input.run_id)
                    .is_none_or(|run| *run.stopped.borrow());
                if stopped {
                    runs.queue.retain(|id| *id != input.run_id);
                    return false;
                }
                if runs.queue.front() == Some(&input.run_id) && runs.running.len() < input.max_parallel {
                    runs.queue.pop_front();
                    runs.running.push(input.run_id);
                    return true;
                }
            }
            freed.await;
        }
    }
}

impl ReleaseAgentSlot for InMemoryAgentRunsAdapter {
    fn execute(&self, run_id: AgentRunId) {
        let mut runs = self.runs.lock().unwrap();
        runs.running.retain(|id| *id != run_id);
        runs.queue.retain(|id| *id != run_id);
        runs.going.remove(&run_id);
        self.freed.notify_waiters();
    }
}

#[async_trait]
impl StopAgentRuns for InMemoryAgentRunsAdapter {
    async fn execute(&self, run_ids: Vec<AgentRunId>) -> usize {
        let mut ends = self.ask_to_stop(&run_ids);
        for end in &mut ends {
            // It fails once the run is released.
            while end.changed().await.is_ok() {}
        }
        ends.len()
    }
}

#[async_trait]
impl WaitAgentStopped for InMemoryAgentRunsAdapter {
    async fn execute(&self, run_id: AgentRunId) {
        let watcher = self
            .runs
            .lock()
            .unwrap()
            .going
            .get(&run_id)
            .map(|run| run.stopped.subscribe());
        if let Some(mut stopped) = watcher {
            if stopped.wait_for(|asked| *asked).await.is_ok() {
                return;
            }
        }
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
#[path = "in_memory_agent_runs_adapter_tests.rs"]
mod tests;
