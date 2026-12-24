use crate::entities::LlmTurn;
use crate::value_objects::Block;

/// What asking the model for its next reply gave.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentTurn {
    Finished(LlmTurn),
    /// The user stopped the agent: what it had written, if anything.
    Stopped(Vec<Block>),
}
