/// What claiming a slot for a run gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentSlotClaim {
    /// A slot was free: the agent can run now.
    Running,
    /// Every slot is taken: the run waits in the queue.
    Queued,
}
